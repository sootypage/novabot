use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use tokio::sync::Mutex;

use super::*;

const FILE: &str = "moderation_cases.json";
const BANS: &str = "temporary_bans.json";
const LOCKS: &str = "channel_lockdowns.json";
static CASE_LOCK: Mutex<()> = Mutex::const_new(());
static ACTION_LOCK: Mutex<()> = Mutex::const_new(());
const LOCKED_PERMISSIONS: Permissions = Permissions::SEND_MESSAGES
    .union(Permissions::SEND_MESSAGES_IN_THREADS)
    .union(Permissions::CREATE_PUBLIC_THREADS)
    .union(Permissions::CREATE_PRIVATE_THREADS);

#[derive(Deserialize, Serialize)]
pub(super) struct Case {
    pub(super) number: usize,
    pub(super) target: Option<u64>,
    actor: Option<u64>,
    channel: Option<u64>,
    action: String,
    reason: String,
    created: i64,
}

pub async fn record(
    guild: u64,
    action: &str,
    actor: Option<u64>,
    target: Option<u64>,
    channel: Option<u64>,
    reason: &str,
) -> Result<usize> {
    let _guard = CASE_LOCK.lock().await;
    let mut cases: Vec<Case> = storage::load_json(guild, FILE)?.unwrap_or_default();
    let number = cases.last().map_or(1, |case_| case_.number + 1);
    cases.push(Case {
        number,
        target,
        actor,
        channel,
        action: action.into(),
        reason: reason.into(),
        created: now(),
    });
    storage::save_json(guild, FILE, &cases)?;
    Ok(number)
}

pub(super) fn get_case(guild: u64, number: usize) -> Result<Case> {
    let cases: Vec<Case> = storage::load_json(guild, FILE)?.unwrap_or_default();
    cases
        .into_iter()
        .find(|case_| case_.number == number)
        .ok_or_else(|| problem("Case not found."))
}

#[derive(Deserialize, Serialize)]
struct TempBan {
    until: i64,
    marker: String,
}

pub(super) async fn expire_bans(http: &Http, id: u64) -> Result<()> {
    let _guard = ACTION_LOCK.lock().await;
    let Some(mut entries) = storage::load_json::<BTreeMap<u64, TempBan>>(id, BANS)? else {
        return Ok(());
    };
    let guild = GuildId::new(id);
    let due: Vec<_> = entries
        .iter()
        .filter(|(_, ban)| ban.until <= now())
        .map(|(user, _)| *user)
        .collect();
    for user_id in due {
        let target = UserId::new(user_id);
        match http.get_ban(guild, target).await {
            Ok(Some(ban)) => {
                if ban
                    .reason
                    .as_deref()
                    .is_some_and(|reason| reason.starts_with(&entries[&user_id].marker))
                {
                    if let Err(error) = guild.unban(http, target).await {
                        eprintln!("Couldn't expire temporary ban for {target}: {error}");
                        continue;
                    }
                    if let Err(error) = record(
                        id,
                        "Temporary ban expired",
                        None,
                        Some(user_id),
                        None,
                        "Automatic expiry",
                    )
                    .await
                    {
                        eprintln!("Couldn't record expired temporary ban: {error:#}");
                    }
                }
            }
            Ok(None) => (),
            Err(error) => {
                eprintln!("Couldn't check temporary ban for {target}: {error}");
                continue;
            }
        }
        entries.remove(&user_id);
        storage::save_json(id, BANS, &entries)?;
    }
    Ok(())
}

pub(super) async fn manageable(
    command: &Invocation<'_>,
    guild: &PartialGuild,
    target: UserId,
) -> Result<Member> {
    let member = guild.member(command.http(), target).await?;
    let actor = guild.member(command.http(), command.user()).await?;
    let bot = guild.member(command.http(), command.bot()).await?;
    require(
        outranks(guild, &actor, &member) && outranks(guild, &bot, &member),
        "You and NovaBot must both outrank the target member.",
    )?;
    Ok(member)
}

fn outranks(guild: &PartialGuild, actor: &Member, target: &Member) -> bool {
    if actor.user.id == target.user.id || target.user.id == guild.owner_id {
        return false;
    }
    if actor.user.id == guild.owner_id {
        return true;
    }
    let highest = |member: &Member| {
        member
            .roles
            .iter()
            .filter_map(|id| guild.roles.get(id))
            .max_by_key(|role| (role.position, std::cmp::Reverse(role.id)))
            .map(|role| (role.position, std::cmp::Reverse(role.id)))
    };
    highest(actor) > highest(target)
}

#[derive(Deserialize, Serialize)]
struct SavedOverwrite {
    id: u64,
    member: bool,
    allow: Permissions,
    deny: Permissions,
    existed: bool,
}

impl SavedOverwrite {
    fn from_overwrite(overwrite: &PermissionOverwrite, existed: bool) -> Self {
        let (id, member) = match overwrite.kind {
            PermissionOverwriteType::Role(role) => (role.get(), false),
            PermissionOverwriteType::Member(member) => (member.get(), true),
            _ => unreachable!("Unsupported channel overwrite"),
        };
        Self {
            id,
            member,
            allow: overwrite.allow & LOCKED_PERMISSIONS,
            deny: overwrite.deny & LOCKED_PERMISSIONS,
            existed,
        }
    }

    fn kind(&self) -> PermissionOverwriteType {
        if self.member {
            PermissionOverwriteType::Member(UserId::new(self.id))
        } else {
            PermissionOverwriteType::Role(RoleId::new(self.id))
        }
    }
}

async fn lockdown(command: &Invocation<'_>, name: &str) -> Result<()> {
    let _guard = ACTION_LOCK.lock().await;
    let guild = command.guild().await?;
    let id = if command.args.is_empty() {
        command.msg.channel_id
    } else {
        command.channel_arg(0)?
    };
    let mut channel = command.channel(id).await?;
    let actor = guild.member(command.http(), command.user()).await?;
    require(
        guild.user_permissions_in(&channel, &actor).manage_roles(),
        "You need Manage Roles in the target channel.",
    )?;
    require(
        matches!(channel.kind, ChannelType::Text | ChannelType::News),
        "Choose a text or announcement channel.",
    )?;
    let mut locks: BTreeMap<u64, Vec<SavedOverwrite>> =
        storage::load_json(guild.id.get(), LOCKS)?.unwrap_or_default();
    let mut overwrites = channel.permission_overwrites.clone();
    let everyone = PermissionOverwriteType::Role(RoleId::new(guild.id.get()));
    let bot = PermissionOverwriteType::Member(command.bot());
    if name == "lockdown" {
        require(
            !locks.contains_key(&id.get()),
            "This channel already has a saved lockdown. Use !unlock first.",
        )?;
        for kind in [everyone, bot] {
            if !overwrites.iter().any(|entry| entry.kind == kind) {
                overwrites.push(PermissionOverwrite {
                    kind,
                    allow: Permissions::empty(),
                    deny: Permissions::empty(),
                });
            }
        }
        let mut saved = Vec::new();
        for overwrite in &mut overwrites {
            if overwrite.kind == everyone
                || overwrite.kind == bot
                || overwrite.allow.intersects(LOCKED_PERMISSIONS)
            {
                let existed = channel
                    .permission_overwrites
                    .iter()
                    .any(|entry| entry.kind == overwrite.kind);
                saved.push(SavedOverwrite::from_overwrite(overwrite, existed));
                overwrite.allow.remove(LOCKED_PERMISSIONS);
                if overwrite.kind == everyone {
                    overwrite.deny.insert(LOCKED_PERMISSIONS);
                } else if overwrite.kind == bot {
                    overwrite.allow.insert(Permissions::SEND_MESSAGES);
                    overwrite.deny.remove(Permissions::SEND_MESSAGES);
                }
            }
        }
        locks.insert(id.get(), saved);
        storage::save_json(guild.id.get(), LOCKS, &locks)?;
        channel
            .edit(command.http(), EditChannel::new().permissions(overwrites))
            .await?;
    } else {
        let saved = locks
            .get(&id.get())
            .ok_or_else(|| problem("No saved lockdown exists for this channel."))?;
        for entry in saved {
            if let Some(overwrite) = overwrites
                .iter_mut()
                .find(|overwrite| overwrite.kind == entry.kind())
            {
                overwrite.allow = (overwrite.allow - LOCKED_PERMISSIONS) | entry.allow;
                overwrite.deny = (overwrite.deny - LOCKED_PERMISSIONS) | entry.deny;
            } else if entry.existed {
                overwrites.push(PermissionOverwrite {
                    kind: entry.kind(),
                    allow: entry.allow,
                    deny: entry.deny,
                });
            }
        }
        overwrites.retain(|overwrite| {
            !overwrite.allow.is_empty()
                || !overwrite.deny.is_empty()
                || !saved
                    .iter()
                    .any(|entry| entry.kind() == overwrite.kind && !entry.existed)
        });
        channel
            .edit(command.http(), EditChannel::new().permissions(overwrites))
            .await?;
        locks.remove(&id.get());
        storage::save_json(guild.id.get(), LOCKS, &locks)?;
    }
    log(
        command,
        guild.id,
        name,
        None,
        "Channel permissions updated",
        id,
    )
    .await;
    command
        .reply(format!(
            "{} <#{id}>.",
            if name == "lockdown" {
                "Locked"
            } else {
                "Unlocked"
            }
        ))
        .await
}

async fn purge(command: &Invocation<'_>) -> Result<()> {
    let guild = command.guild().await?;
    let channel = command.channel(command.msg.channel_id).await?;
    let actor = guild.member(command.http(), command.user()).await?;
    require(
        guild
            .user_permissions_in(&channel, &actor)
            .manage_messages(),
        "You need Manage Messages in this channel.",
    )?;
    let amount: u8 = command.value(0, "Usage: !purge <1–100> [@user]")?;
    require(
        (1..=100).contains(&amount) && command.args.len() <= 2,
        "Usage: !purge <1–100> [@user]",
    )?;
    let target = command
        .args
        .get(1)
        .map(|_| command.user_arg(1))
        .transpose()?;
    let limit = if target.is_some() { 100 } else { amount };
    let messages = channel
        .id
        .messages(
            command.http(),
            GetMessages::new().before(command.msg.id).limit(limit),
        )
        .await?;
    let cutoff = now() - 14 * 86400 + 60;
    let selected: Vec<_> = messages
        .iter()
        .filter(|msg| target.is_none_or(|id| msg.author.id == id))
        .take(amount.into())
        .map(|msg| msg.id)
        .collect();
    let (recent, old): (Vec<_>, Vec<_>) = selected
        .into_iter()
        .partition(|id| id.created_at().unix_timestamp() > cutoff);
    let mut deleted = 0;
    let mut individual = old;
    if recent.len() >= 2 {
        if channel
            .id
            .delete_messages(command.http(), &recent)
            .await
            .is_ok()
        {
            deleted += recent.len();
        } else {
            individual.extend(recent);
        }
    } else {
        individual.extend(recent);
    }
    for id in individual {
        if channel.id.delete_message(command.http(), id).await.is_ok() {
            deleted += 1;
        }
    }
    if deleted > 0 {
        log(
            command,
            guild.id,
            "Purge",
            target,
            &format!("Deleted {deleted} message(s)"),
            channel.id,
        )
        .await;
    }
    command
        .reply(format!("Deleted {deleted} message(s)."))
        .await
}

async fn log(
    command: &Invocation<'_>,
    guild: GuildId,
    action: &str,
    target: Option<UserId>,
    reason: &str,
    channel: ChannelId,
) {
    crate::events::modlogs::log_action_details(
        command.ctx,
        guild.get(),
        action,
        Some(command.user().get()),
        target.map(UserId::get),
        reason,
        Some(channel.get()),
        Vec::new(),
    )
    .await;
}

pub(super) async fn execute(command: &Invocation<'_>, name: &str) -> Result<()> {
    match name {
        "purge" | "clear" => return purge(command).await,
        "lockdown" | "unlock" => return lockdown(command, name).await,
        _ => {}
    }
    let permission = match name {
        "tempban" => Permissions::BAN_MEMBERS,
        "nick" => Permissions::MANAGE_NICKNAMES,
        _ => Permissions::MODERATE_MEMBERS,
    };
    let guild = command.require_guild(permission).await?;
    let id = guild.id.get();
    match name {
        "case" => {
            let case_ = get_case(id, command.value(0, "Usage: !case <number>")?)?;
            command
                .private(format!(
                    "Case #{} · {} · <t:{}:f>\nModerator: {:?} · Target: {:?} · Channel: {:?}\n{}",
                    case_.number,
                    case_.action,
                    case_.created,
                    case_.actor,
                    case_.target,
                    case_.channel,
                    case_.reason
                ))
                .await
        }
        "cases" => {
            let target = command.user_arg(0)?;
            let cases: Vec<Case> = storage::load_json(id, FILE)?.unwrap_or_default();
            let lines: Vec<_> = cases
                .iter()
                .rev()
                .filter(|case_| case_.target == Some(target.get()))
                .take(12)
                .map(|case_| {
                    format!(
                        "#{} · {} · <t:{}:d>",
                        case_.number, case_.action, case_.created
                    )
                })
                .collect();
            command
                .private(if lines.is_empty() {
                    "No cases found for that member.".into()
                } else {
                    lines.join("\n")
                })
                .await
        }
        "modnote" => {
            let target = command.user_arg(0)?;
            let reason = command.text(
                1,
                500,
                "Usage: !modnote @user <private note, up to 500 characters>",
            )?;
            // Keep notes in staff DMs even when a moderator enters the command in a public channel.
            command.msg.delete(command.http()).await?;
            let number = record(
                id,
                "Staff note",
                Some(command.user().get()),
                Some(target.get()),
                None,
                &reason,
            )
            .await?;
            command
                .reply(format!("Saved private staff note as case #{number}."))
                .await
        }
        "timeout" | "untimeout" | "tempban" | "nick" => {
            let target = command.user_arg(0)?;
            let mut member = manageable(command, &guild, target).await?;
            if name == "timeout" {
                let seconds =
                    duration(command.args.get(1).copied().unwrap_or_default(), 28 * 86400)?;
                member
                    .disable_communication_until_datetime(
                        command.http(),
                        Timestamp::from_unix_timestamp(now() + seconds)?,
                    )
                    .await?;
            } else if name == "untimeout" {
                member.enable_communication(command.http()).await?;
            } else if name == "nick" {
                let nickname =
                    command.text(1, 32, "Usage: !nick @user <nickname up to 32 characters>")?;
                guild
                    .id
                    .edit_member(command.http(), target, EditMember::new().nickname(nickname))
                    .await?;
            } else {
                let seconds = duration(
                    command.args.get(1).copied().unwrap_or_default(),
                    365 * 86400,
                )?;
                let _guard = ACTION_LOCK.lock().await;
                let mut bans: BTreeMap<u64, TempBan> =
                    storage::load_json(id, BANS)?.unwrap_or_default();
                match command.http().get_ban(guild.id, target).await {
                    Ok(Some(_)) => return Err(problem("This member is already banned.")),
                    Ok(None) => (),
                    Err(error) => return Err(error.into()),
                }
                let marker = format!("[NovaBot {}]", uuid::Uuid::new_v4());
                let reason = format!("{marker} {}", command.reason(2));
                bans.insert(
                    target.get(),
                    TempBan {
                        until: now() + seconds,
                        marker,
                    },
                );
                storage::save_json(id, BANS, &bans)?;
                guild
                    .id
                    .ban_with_reason(command.http(), target, 0, &reason)
                    .await?;
            }
            let reason = match name {
                "timeout" | "tempban" => command.reason(2),
                "nick" => "Nickname updated.".into(),
                _ => "Timeout removed.".into(),
            };
            log(
                command,
                guild.id,
                name,
                Some(target),
                &reason,
                command.msg.channel_id,
            )
            .await;
            command
                .reply(format!("Completed {name} for <@{target}>."))
                .await
        }
        _ => unreachable!(),
    }
}
