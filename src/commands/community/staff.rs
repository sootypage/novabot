use std::{collections::BTreeMap, fmt::Write};

use serde::{Deserialize, Serialize};
use tokio::sync::Mutex;

use super::*;

const QUARANTINE: &str = "quarantine.json";
const RULES: &str = "rules_channel.json";
const INCIDENTS: &str = "security_incidents.json";
static LOCK: Mutex<()> = Mutex::const_new(());

#[derive(Deserialize, Serialize)]
struct Incident {
    time: i64,
    user: UserId,
    channel: ChannelId,
    reason: String,
    action: String,
}

pub async fn record_incident(guild: u64, msg: &Message, reason: &str, action: &str) -> Result<()> {
    let _lock = LOCK.lock().await;
    let mut incidents: Vec<Incident> = storage::load_json(guild, INCIDENTS)?.unwrap_or_default();
    incidents.push(Incident {
        time: now(),
        user: msg.author.id,
        channel: msg.channel_id,
        reason: reason.into(),
        action: action.into(),
    });
    if incidents.len() > 250 {
        incidents.remove(0);
    }
    storage::save_json(guild, INCIDENTS, &incidents)
}

pub async fn security_status(
    command: &Invocation<'_>,
    settings: &crate::security::settings::SecuritySettings,
    sub: &str,
) -> Result<()> {
    if sub == "status" {
        let detector = {
            let data = command.ctx.data.read().await;
            data.get::<crate::security::SecurityManager>().cloned()
        };
        let count = if let Some(manager) = detector {
            manager.image_detector.lock().await.reference_hashes.len()
        } else {
            0
        };
        return command.reply(format!("Scam image detection: {} ({} reference hashes)\nBlocked links: {} · Blocked words: {}\nLog channel: {}",
            if settings.scam_image_detection_enabled { "on" } else { "off" }, count,
            settings.blocked_links.len(), settings.blocked_words.len(),
            settings.log_channel_id.map_or_else(|| "unset".into(), |id| format!("<#{id}>")))).await;
    }
    let guild = command.guild_id()?.get();
    let incidents: Vec<Incident> = storage::load_json(guild, INCIDENTS)?.unwrap_or_default();
    let lines: Vec<_> = incidents
        .iter()
        .rev()
        .take(10)
        .map(|entry| {
            format!(
                "<t:{}:f> · user {} · channel {} · {} · {}",
                entry.time, entry.user, entry.channel, entry.reason, entry.action
            )
        })
        .collect();
    command
        .private(if lines.is_empty() {
            "No recorded security incidents.".into()
        } else {
            lines.join("\n")
        })
        .await
}

#[derive(Default, Deserialize, Serialize)]
struct Quarantine {
    role: Option<RoleId>,
    members: BTreeMap<UserId, Restriction>,
}

#[derive(Deserialize, Serialize)]
struct Restriction {
    until: i64,
    original_until: Option<i64>,
    added_role: bool,
}

pub(super) fn is_quarantine_role(guild: u64, role: RoleId) -> Result<bool> {
    Ok(
        storage::load_json::<Quarantine>(guild, QUARANTINE)?.and_then(|value| value.role)
            == Some(role),
    )
}

async fn quarantine(command: &Invocation<'_>) -> Result<()> {
    let guild = command
        .require_guild(Permissions::MODERATE_MEMBERS | Permissions::MANAGE_ROLES)
        .await?;
    let id = guild.id.get();
    let _lock = LOCK.lock().await;
    let mut state: Quarantine = storage::load_json(id, QUARANTINE)?.unwrap_or_default();
    let actor = guild.member(command.http(), command.user()).await?;
    let bot = guild.member(command.http(), command.bot()).await?;
    if command.args.first() == Some(&"setup") {
        let _role_config = super::roles::CONFIG.lock().await;
        let role = command.role_arg(1)?;
        super::roles::assignable_role(&guild, role, &actor)?;
        let candidate = super::roles::assignable_role(&guild, role, &bot)?;
        require(
            candidate.permissions.is_empty(),
            "Use a dedicated quarantine role with no server permissions.",
        )?;
        require(
            !super::roles::bound_to_role(id, role)? && !super::tickets::is_staff_role(id, role)?,
            "This role already has a different purpose.",
        )?;
        require(
            state.members.is_empty() || state.role == Some(role),
            "Release existing quarantines before changing roles.",
        )?;
        state.role = Some(role);
        storage::save_json(id, QUARANTINE, &state)?;
        return command.reply("Quarantine role configured. A quarantine applies a 24-hour Discord timeout and adds the role for staff review.").await;
    }
    let role = state
        .role
        .ok_or_else(|| problem("Set up a dedicated role with !quarantine setup @role."))?;
    super::roles::assignable_role(&guild, role, &actor)?;
    super::roles::assignable_role(&guild, role, &bot)?;
    let releasing = command.args.first() == Some(&"release");
    let target = command.user_arg(usize::from(releasing))?;
    let mut member = super::moderation::manageable(command, &guild, target).await?;
    let current = member
        .communication_disabled_until
        .map(|value| value.unix_timestamp());
    let reason = command.reason(1 + usize::from(releasing));
    if releasing {
        let entry = state
            .members
            .get(&target)
            .ok_or_else(|| problem("That member is not in NovaBot's quarantine records."))?;
        if current == Some(entry.until) && current.is_some_and(|value| value > now()) {
            if let Some(original) = entry.original_until.filter(|value| *value > now()) {
                member
                    .disable_communication_until_datetime(
                        command.http(),
                        Timestamp::from_unix_timestamp(original)?,
                    )
                    .await?;
            } else {
                member.enable_communication(command.http()).await?;
            }
        }
        if entry.added_role && member.roles.contains(&role) {
            member.remove_role(command.http(), role).await?;
        }
        state.members.remove(&target);
        storage::save_json(id, QUARANTINE, &state)?;
    } else {
        require(
            !state.members.contains_key(&target),
            "That member is already quarantined. Release them before starting another quarantine.",
        )?;
        require(
            guild
                .roles
                .get(&role)
                .is_some_and(|role| role.permissions.is_empty()),
            "The quarantine role can no longer be assigned safely.",
        )?;
        let original_until = current.filter(|value| *value > now());
        let until = (now() + 86400).max(original_until.unwrap_or_default());
        state.members.insert(
            target,
            Restriction {
                until,
                original_until,
                added_role: !member.roles.contains(&role),
            },
        );
        storage::save_json(id, QUARANTINE, &state)?;
        member
            .disable_communication_until_datetime(
                command.http(),
                Timestamp::from_unix_timestamp(until)?,
            )
            .await?;
        member.add_role(command.http(), role).await?;
    }
    let action = if releasing {
        "Quarantine released"
    } else {
        "Quarantine applied"
    };
    crate::events::modlogs::log_action(
        command.ctx,
        id,
        action,
        command.user().get(),
        target.get(),
        &reason,
    )
    .await;
    command.reply(format!("{action} for <@{target}>.")).await
}

pub(super) async fn execute(command: &Invocation<'_>, name: &str) -> Result<()> {
    match name {
        "patchnotes" => {
            let version = env!("CARGO_PKG_VERSION");
            let requested = command
                .args
                .first()
                .copied()
                .unwrap_or(version)
                .trim_start_matches('v');
            require(
                requested == version || requested == "latest",
                format!("Available patch notes: v{version} or latest."),
            )?;
            command.reply(format!("**NovaBot v{version}**\n• Moderation cases, timed bans, channel lockdowns, and staff tools\n• Private tickets with transcripts, reports, and appeals\n• Reaction roles, rules, events, reminders, and time zones\n• Hangman, trivia, Connect Four, rock-paper-scissors, and jokes\n• Coin shop, inventory, profiles, achievements, quests, and streaks\n• Ubuntu scam reference directory support")).await
        }
        "rules" => {
            let guild = command.guild().await?;
            if command.args.first() == Some(&"set") {
                command.require_guild(Permissions::MANAGE_GUILD).await?;
                let channel = command.channel(command.channel_arg(1)?).await?;
                storage::save_json(guild.id.get(), RULES, &channel.id)?;
                return command
                    .reply(format!("Rules channel set to <#{}>.", channel.id))
                    .await;
            }
            let channel = storage::load_json::<ChannelId>(guild.id.get(), RULES)?
                .or(guild.rules_channel_id)
                .ok_or_else(|| {
                    problem("A rules channel hasn't been set. Staff can use !rules set #channel.")
                })?;
            command
                .reply(format!("Read this server's rules in <#{channel}>."))
                .await
        }
        "quarantine" => quarantine(command).await,
        "permissions" | "botcheck" => {
            let guild = command.guild().await?;
            let permissions = if name == "botcheck" {
                Permissions::MANAGE_GUILD
            } else {
                Permissions::MANAGE_ROLES
            };
            command.require_guild(permissions).await?;
            let target = if name == "botcheck" {
                command.bot()
            } else {
                command.user_arg(0)?
            };
            let channel_position = usize::from(name == "permissions");
            let channel = if command.args.len() > channel_position {
                command.channel_arg(channel_position)?
            } else {
                command.msg.channel_id
            };
            let channel = command.channel(channel).await?;
            let actor = guild.member(command.http(), command.user()).await?;
            require(
                guild.user_permissions_in(&channel, &actor).view_channel(),
                "You need access to that channel.",
            )?;
            let member = guild.member(command.http(), target).await?;
            let permissions = guild.user_permissions_in(&channel, &member);
            if name == "permissions" {
                return command
                    .private(format!(
                        "Permissions for {target} in #{}:\n{}",
                        channel.name,
                        permissions.get_permission_names().join(", ")
                    ))
                    .await;
            }
            let needed = Permissions::VIEW_CHANNEL
                | Permissions::SEND_MESSAGES
                | Permissions::READ_MESSAGE_HISTORY
                | Permissions::EMBED_LINKS
                | Permissions::ADD_REACTIONS
                | Permissions::ATTACH_FILES
                | Permissions::MANAGE_MESSAGES;
            let missing = needed - permissions;
            command
                .reply(if missing.is_empty() {
                    format!(
                        "NovaBot has the expected text and moderation permissions in <#{}>.",
                        channel.id
                    )
                } else {
                    format!(
                        "NovaBot lacks these permissions in <#{}>: {}.",
                        channel.id,
                        missing.get_permission_names().join(", ")
                    )
                })
                .await
        }
        "inviteaudit" => {
            let guild = command.require_guild(Permissions::MANAGE_GUILD).await?;
            let invites = guild.id.invites(command.http()).await?;
            let lines: Vec<_> = invites
                .iter()
                .take(20)
                .map(|invite| {
                    format!(
                        "{} · {} uses · channel {}",
                        invite.code, invite.uses, invite.channel.id
                    )
                })
                .collect();
            command
                .private(if lines.is_empty() {
                    "No active invites.".into()
                } else {
                    lines.join("\n")
                })
                .await
        }
        "audit" => {
            let guild = command.require_guild(Permissions::VIEW_AUDIT_LOG).await?;
            let filter = command.args.join(" ").to_ascii_lowercase();
            let logs = guild
                .id
                .audit_logs(command.http(), None, None, None, Some(50))
                .await?;
            let mut lines = String::new();
            for entry in logs
                .entries
                .iter()
                .filter(|entry| {
                    format!("{:?}", entry.action)
                        .to_ascii_lowercase()
                        .contains(&filter)
                })
                .take(10)
            {
                writeln!(
                    lines,
                    "<t:{}:R> · {:?} · actor {} · target {:?}",
                    entry.id.created_at().unix_timestamp(),
                    entry.action,
                    entry.user_id,
                    entry.target_id
                )?;
            }
            command
                .private(if lines.is_empty() {
                    "No matching entries in the latest 50 audit events.".into()
                } else {
                    lines
                })
                .await
        }
        "config" => config(command).await,
        _ => unreachable!(),
    }
}

async fn config(command: &Invocation<'_>) -> Result<()> {
    let id = command
        .require_guild(Permissions::MANAGE_GUILD)
        .await?
        .id
        .get();
    let security = crate::security::load_settings(id)?;
    let settings: crate::commands::server::settings::ServerSettings =
        storage::load_json(id, "settings.json")?.unwrap_or_default();
    let commands = crate::commands::server::commands::CommandSettings::load(id);
    let config = serde_json::json!({
        "settings": settings,
        "commands": commands,
        "rules_channel": storage::load_json::<ChannelId>(id, RULES)?,
        "security": {
            "log_channel_id": security.log_channel_id,
            "scam_image_detection_enabled": security.scam_image_detection_enabled,
            "anti_raid_enabled": security.anti_raid_enabled,
            "anti_spam_enabled": security.anti_spam_enabled,
            "anti_nuke_enabled": security.anti_nuke_enabled,
            "blocked_link_count": security.blocked_links.len(),
            "blocked_word_count": security.blocked_words.len()
        }
    });
    if command.args.first() == Some(&"export") {
        let file = CreateAttachment::bytes(
            serde_json::to_vec_pretty(&config)?,
            format!("novabot-config-{id}.json"),
        );
        command
            .user()
            .direct_message(
                command.http(),
                message("NovaBot server settings").add_file(file),
            )
            .await
            .map_err(|_| {
                problem("I couldn't DM the settings export. Check your direct message settings.")
            })?;
        return command
            .reply("I sent you the configuration export privately.")
            .await;
    }
    require(
        command.args.is_empty() || command.args.first() == Some(&"show"),
        "Usage: !config show [settings|commands|security] or !config export.",
    )?;
    let feature = command.args.get(1).copied().unwrap_or("settings");
    let value = config
        .get(feature)
        .ok_or_else(|| problem("Choose settings, commands, or security."))?;
    command
        .private(format!(
            "\x60\x60\x60json\n{}\n\x60\x60\x60",
            serde_json::to_string_pretty(value)?
        ))
        .await
}
