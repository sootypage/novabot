use super::{models::*, *};
use anyhow::{ensure, Result};

pub fn emoji_key(emoji: &ReactionType) -> String {
    match emoji {
        ReactionType::Unicode(text) => format!("unicode:{}", text),
        ReactionType::Custom { id, .. } => format!("custom:{}", id),
        _ => String::new(),
    }
}

pub fn self_assignable(role: &Role, guild: GuildId) -> bool {
    let privileged = Permissions::ADMINISTRATOR
        | Permissions::MANAGE_GUILD
        | Permissions::MANAGE_ROLES
        | Permissions::MANAGE_CHANNELS
        | Permissions::BAN_MEMBERS
        | Permissions::KICK_MEMBERS
        | Permissions::MODERATE_MEMBERS
        | Permissions::MANAGE_MESSAGES
        | Permissions::MANAGE_WEBHOOKS
        | Permissions::MENTION_EVERYONE
        | Permissions::MANAGE_THREADS;
    role.id.get() != guild.get() && !role.managed && !role.permissions.intersects(privileged)
}

pub async fn validate_role(
    ctx: &Context,
    guild: GuildId,
    role_id: RoleId,
    actor: Option<UserId>,
) -> Result<()> {
    let partial = guild.to_partial_guild(&ctx.http).await?;
    let role = partial
        .roles
        .get(&role_id)
        .ok_or_else(|| anyhow::anyhow!("Role not found in this server."))?;
    ensure!(
        self_assignable(role, guild),
        "Use a normal member role. Staff, managed and @everyone roles cannot be self-assigned."
    );
    let bot_id = ctx.cache.current_user().id;
    let bot = guild.member(&ctx.http, bot_id).await?;
    ensure!(
        partial.roles.iter().any(
            |(id, role)| (id.get() == guild.get() || bot.roles.contains(id))
                && role
                    .permissions
                    .intersects(Permissions::MANAGE_ROLES | Permissions::ADMINISTRATOR)
        ),
        "The bot needs Manage Roles permission."
    );
    let highest = |member: &Member| {
        member
            .roles
            .iter()
            .filter_map(|id| partial.roles.get(id))
            .map(|r| r.position)
            .max()
            .unwrap_or(0)
    };
    ensure!(
        role.position < highest(&bot),
        "Move the bot's role above the reaction role."
    );
    if let Some(actor) = actor {
        if actor != partial.owner_id {
            let member = guild.member(&ctx.http, actor).await?;
            ensure!(
                role.position < highest(&member),
                "Choose a role below your own highest role."
            );
        }
    }
    // Do not allow support-channel access to be obtained through self-assignment.
    let state = load(guild)?;
    ensure!(
        !state
            .ticket_config
            .as_ref()
            .is_some_and(|c| c.support_role_id == role_id.get())
            && !state
                .tickets
                .values()
                .any(|t| t.support_role_id == role_id.get()),
        "Ticket support roles cannot be self-assigned."
    );
    Ok(())
}

pub async fn command(
    ctx: &Context,
    msg: &Message,
    args: &[&str],
    state: &mut GuildState,
) -> Result<()> {
    let guild = require(ctx, msg, Permissions::MANAGE_ROLES).await?;
    match args.first().copied() {
        Some("add") => {
            ensure!(args.len() == 5, "Usage: !reactionrole add #channel <message_id> <emoji> @Role");
            let channel = ChannelId::new(snowflake(args[1])?);
            let message_id = snowflake(args[2])?;
            let emoji = ReactionType::try_from(args[3])?;
            let key = emoji_key(&emoji);
            ensure!(!key.is_empty(), "Choose a Unicode emoji or a server custom emoji.");
            let role = RoleId::new(snowflake(args[4])?);
            validate_role(ctx, guild, role, Some(msg.author.id)).await?;
            let target_channel = channel.to_channel(&ctx.http).await?.guild().ok_or_else(|| anyhow::anyhow!("Choose a server channel."))?;
            ensure!(target_channel.guild_id == guild, "Choose a channel in this server.");
            let message = channel.message(&ctx.http, message_id).await?;
            ensure!(message.author.id == ctx.cache.current_user().id, "Use a message sent by this bot. Create one with !reactionrole panel <text>.");
            ensure!(!state.reaction_roles.iter().any(|r| r.message_id == message_id && r.emoji == key), "This emoji already has a mapping on that message; remove it first.");
            // One mapping per role avoids a remove event revoking a role still selected elsewhere.
            ensure!(!state.reaction_roles.iter().any(|r| r.role_id == role.get()), "This role already has a reaction mapping. Remove that mapping first.");
            ensure!(state.reaction_roles.len() < 100, "This server already has 100 reaction-role mappings.");
            message.react(&ctx.http, emoji).await?;
            state.reaction_roles.push(ReactionRole { channel_id: channel.get(), message_id, emoji: key, role_id: role.get() });
            save(guild, state)?;
            say(ctx, msg.channel_id, format!("Reaction role added: {} gives <@&{}>. Removing the reaction removes the role. Existing reactions must be removed and added again.", args[3], role)).await?;
        }
        Some("remove") => {
            ensure!(args.len() == 3, "Usage: !reactionrole remove <message_id> <emoji>");
            let id = snowflake(args[1])?;
            let key = emoji_key(&ReactionType::try_from(args[2])?);
            let before = state.reaction_roles.len();
            state.reaction_roles.retain(|r| !(r.message_id == id && r.emoji == key));
            ensure!(before != state.reaction_roles.len(), "No matching reaction-role mapping exists.");
            save(guild, state)?;
            say(ctx, msg.channel_id, "Mapping removed. Existing member roles have been kept.").await?;
        }
        Some("panel") => {
            ensure!(args.len() >= 2, "Usage: !reactionrole panel <instructions>");
            let text = args[1..].join(" ");
            ensure!(text.chars().count() <= 1500, "Panel text must be at most 1500 characters.");
            let panel = say(ctx, msg.channel_id, text).await?;
            say(ctx, msg.channel_id, format!("Panel ID: `{}`. Add mappings with !reactionrole add <#{}> {} <emoji> @Role", panel.id, msg.channel_id, panel.id)).await?;
        }
        Some("list") => {
            let text = if state.reaction_roles.is_empty() { "No reaction roles configured.".into() }
                else { state.reaction_roles.iter().take(20).map(|r| format!("Message `{}` in <#{}> → <@&{}> ({})", r.message_id, r.channel_id, r.role_id, r.emoji)).collect::<Vec<_>>().join("\n") };
            say(ctx, msg.channel_id, text).await?;
        }
        _ => anyhow::bail!("Usage: !reactionrole panel <text>, !reactionrole add #channel <message_id> <emoji> @Role, !reactionrole remove <message_id> <emoji>, !reactionrole list."),
    }
    Ok(())
}

pub async fn event(ctx: &Context, reaction: &Reaction, added: bool) -> Result<()> {
    let (Some(guild), Some(user)) = (reaction.guild_id, reaction.user_id) else {
        return Ok(());
    };
    if user == ctx.cache.current_user().id {
        return Ok(());
    }
    if !crate::commands::server::commands::CommandSettings::load(guild.get())
        .is_enabled("reactionrole")
    {
        return Ok(());
    }
    let manager = manager(ctx).await?;
    let _guard = manager.gate.lock().await;
    let state = load(guild)?;
    let key = emoji_key(&reaction.emoji);
    let Some(mapping) = state.reaction_roles.iter().find(|r| {
        r.message_id == reaction.message_id.get()
            && r.channel_id == reaction.channel_id.get()
            && r.emoji == key
    }) else {
        return Ok(());
    };
    // Roles may have gained permissions since setup, so recheck on every event.
    validate_role(ctx, guild, RoleId::new(mapping.role_id), None).await?;
    let member = guild.member(&ctx.http, user).await?;
    if member.user.bot {
        return Ok(());
    }
    if added {
        member.add_role(&ctx.http, mapping.role_id).await?;
    } else {
        member.remove_role(&ctx.http, mapping.role_id).await?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn privileged_managed_and_everyone_roles_are_rejected() {
        let guild = GuildId::new(1);
        let mut role = Role::default();
        role.id = RoleId::new(2);
        assert!(self_assignable(&role, guild));
        for permission in [
            Permissions::ADMINISTRATOR,
            Permissions::MANAGE_ROLES,
            Permissions::MODERATE_MEMBERS,
        ] {
            role.permissions = permission;
            assert!(!self_assignable(&role, guild));
        }
        role.permissions = Permissions::empty();
        role.managed = true;
        assert!(!self_assignable(&role, guild));
        role.managed = false;
        role.id = RoleId::new(1);
        assert!(!self_assignable(&role, guild));
    }
}
