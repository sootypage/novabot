use serde::{Deserialize, Serialize};
use tokio::sync::Mutex;

use super::*;

const FILE: &str = "reaction_roles.json";
pub(super) static CONFIG: Mutex<()> = Mutex::const_new(());

#[derive(Deserialize, Serialize)]
struct Binding {
    channel: ChannelId,
    message: MessageId,
    emoji: ReactionType,
    role: RoleId,
}

pub(super) fn assignable_role<'a>(
    guild: &'a PartialGuild,
    role: RoleId,
    actor: &Member,
) -> Result<&'a Role> {
    let role = guild
        .roles
        .get(&role)
        .ok_or_else(|| problem("Choose a role in this server."))?;
    require(
        !role.managed && role.id.get() != guild.id.get(),
        "This role can't be assigned by NovaBot.",
    )?;
    let key = |role: &Role| (role.position, std::cmp::Reverse(role.id));
    let highest = actor
        .roles
        .iter()
        .filter_map(|id| guild.roles.get(id))
        .map(key)
        .max();
    require(
        actor.user.id == guild.owner_id || highest.is_some_and(|highest| highest > key(role)),
        "The role must be below the account's highest role.",
    )?;
    Ok(role)
}

fn unprivileged(role: &Role) -> bool {
    let restricted = Permissions::ADMINISTRATOR
        | Permissions::MANAGE_GUILD
        | Permissions::MANAGE_ROLES
        | Permissions::MANAGE_CHANNELS
        | Permissions::MANAGE_MESSAGES
        | Permissions::MANAGE_WEBHOOKS
        | Permissions::BAN_MEMBERS
        | Permissions::KICK_MEMBERS
        | Permissions::MODERATE_MEMBERS
        | Permissions::VIEW_AUDIT_LOG
        | Permissions::MANAGE_THREADS
        | Permissions::MANAGE_EVENTS
        | Permissions::MUTE_MEMBERS
        | Permissions::DEAFEN_MEMBERS
        | Permissions::MOVE_MEMBERS
        | Permissions::MANAGE_NICKNAMES;
    !role.permissions.intersects(restricted)
}

pub(super) fn bound_to_role(guild: u64, role: RoleId) -> Result<bool> {
    let bindings: Vec<Binding> = storage::load_json(guild, FILE)?.unwrap_or_default();
    Ok(bindings.iter().any(|entry| entry.role == role))
}

pub(super) async fn execute(command: &Invocation<'_>) -> Result<()> {
    let guild = command.require_guild(Permissions::MANAGE_ROLES).await?;
    let id = guild.id.get();
    let _guard = CONFIG.lock().await;
    let mut bindings: Vec<Binding> = storage::load_json(id, FILE)?.unwrap_or_default();
    match command.args.first().copied() {
        Some("list") => {
            let lines: Vec<_> = bindings.iter().take(25).map(|entry| format!("<#{}> · {} · {} → <@&{}>", entry.channel, entry.message, entry.emoji, entry.role)).collect();
            command.reply(if lines.is_empty() { "No reaction roles configured.".into() } else { lines.join("\n") }).await
        }
        Some(sub @ ("add" | "remove")) => {
            let channel = command.channel(command.channel_arg(1)?).await?;
            let actor = guild.member(command.http(), command.user()).await?;
            require(guild.user_permissions_in(&channel, &actor).view_channel(), "You need access to the chosen channel.")?;
            let id_value: u64 = command.value(2, "Provide a Discord message ID.")?;
            require(id_value != 0, "Provide a Discord message ID.")?;
            let message_id = MessageId::new(id_value);
            let emoji = command.args.get(3).filter(|emoji| emoji.len() <= 100).ok_or_else(|| problem("Specify the emoji to react with."))?;
            let emoji = ReactionType::try_from(*emoji).map_err(|_| problem("Specify a Discord or Unicode emoji."))?;
            if sub == "add" {
                require(guild_permissions(&guild, &actor).manage_guild(), "You also need Manage Server to publish reaction roles.")?;
                let role = command.role_arg(4)?;
                let bot = guild.member(command.http(), command.bot()).await?;
                assignable_role(&guild, role, &actor)?;
                let target = assignable_role(&guild, role, &bot)?;
                require(unprivileged(target) && !super::tickets::is_staff_role(id, role)? && !super::staff::is_quarantine_role(id, role)?,
                    "Choose a role without staff permissions or a staff function.")?;
                require(!bindings.iter().any(|entry| entry.role == role || (entry.message == message_id && entry.emoji == emoji)),
                    "That role or message reaction is already bound.")?;
                channel.id.create_reaction(command.http(), message_id, emoji.clone()).await?;
                bindings.push(Binding { channel: channel.id, message: message_id, emoji, role });
            } else {
                let old = bindings.len();
                bindings.retain(|entry| entry.channel != channel.id || entry.message != message_id || entry.emoji != emoji);
                require(bindings.len() != old, "That reaction binding was not found.")?;
            }
            storage::save_json(id, FILE, &bindings)?;
            command.reply(if sub == "add" { "Reaction role added. React to the configured message to get the role." } else { "Reaction role removed. Existing role memberships are retained." }).await
        }
        _ => command.reply("Reaction roles: !reactionrole add #channel <message ID> <emoji> @role, remove #channel <message ID> <emoji>, or list.").await,
    }
}

pub(super) async fn reaction(ctx: &Context, reaction: Reaction, added: bool) -> Result<()> {
    let (Some(guild_id), Some(user)) = (reaction.guild_id, reaction.user_id) else {
        return Ok(());
    };
    if ctx.cache.current_user().id == user {
        return Ok(());
    }
    let _guard = CONFIG.lock().await;
    let Some(bindings) = storage::load_json::<Vec<Binding>>(guild_id.get(), FILE)? else {
        return Ok(());
    };
    let Some(binding) = bindings.iter().find(|entry| {
        entry.channel == reaction.channel_id
            && entry.message == reaction.message_id
            && entry.emoji == reaction.emoji
    }) else {
        return Ok(());
    };
    let guild = guild_id.to_partial_guild(ctx).await?;
    let bot_id = ctx.cache.current_user().id;
    let bot = guild_id.member(&ctx.http, bot_id).await?;
    let member = guild_id.member(&ctx.http, user).await?;
    if member.user.bot {
        return Ok(());
    }
    if added {
        let role = assignable_role(&guild, binding.role, &bot)?;
        if unprivileged(role)
            && !super::tickets::is_staff_role(guild_id.get(), binding.role)?
            && !super::staff::is_quarantine_role(guild_id.get(), binding.role)?
        {
            member.add_role(&ctx.http, binding.role).await?;
        }
    } else if member.roles.contains(&binding.role) {
        member.remove_role(&ctx.http, binding.role).await?;
    }
    Ok(())
}
