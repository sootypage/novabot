use crate::{
    community::{
        self,
        models::{duration, snowflake, ChannelLock},
    },
    events::modlogs,
};
use anyhow::{ensure, Result};
use serenity::all::*;

const LOCK_MASK: Permissions = Permissions::from_bits_retain(
    Permissions::SEND_MESSAGES.bits() | Permissions::SEND_MESSAGES_IN_THREADS.bits(),
);

fn top_position(member: &Member, guild: &PartialGuild) -> u16 {
    member
        .roles
        .iter()
        .filter_map(|id| guild.roles.get(id))
        .map(|r| r.position)
        .max()
        .unwrap_or(0)
}

async fn timeout(ctx: &Context, msg: &Message, args: &[&str], remove: bool) -> Result<()> {
    let guild_id = community::require(ctx, msg, Permissions::MODERATE_MEMBERS).await?;
    ensure!(args.len() >= if remove { 1 } else { 2 }, "Usage: !timeout @user <duration> [reason], or !untimeout @user [reason]. Durations: 10m, 2h, 7d (maximum 28d).");
    let user = UserId::new(snowflake(args[0])?);
    let bot_id = ctx.cache.current_user().id;
    ensure!(
        user != msg.author.id && user != bot_id,
        "You cannot target yourself or this bot."
    );
    let guild = guild_id.to_partial_guild(&ctx.http).await?;
    ensure!(
        user != guild.owner_id,
        "The server owner cannot be timed out."
    );
    let actor = guild_id.member(&ctx.http, msg.author.id).await?;
    let bot = guild_id.member(&ctx.http, bot_id).await?;
    let mut target = guild_id.member(&ctx.http, user).await?;
    ensure!(
        msg.author.id == guild.owner_id
            || top_position(&actor, &guild) > top_position(&target, &guild),
        "Your highest role must be above the member's role."
    );
    ensure!(
        top_position(&bot, &guild) > top_position(&target, &guild),
        "Move the bot's role above the member's role."
    );
    ensure!(
        !guild
            .roles
            .iter()
            .any(
                |(id, role)| (id.get() == guild_id.get() || target.roles.contains(id))
                    && role.permissions.administrator()
            ),
        "Administrators cannot be timed out."
    );
    let reason_start = if remove { 1 } else { 2 };
    let reason = if args.len() > reason_start {
        args[reason_start..].join(" ")
    } else {
        "No reason provided".into()
    };
    ensure!(
        reason.chars().count() <= 500,
        "Reason must be at most 500 characters."
    );
    if remove {
        target.enable_communication(&ctx.http).await?;
    } else {
        let seconds = duration(args[1], 28 * 86400)?;
        let until =
            Timestamp::from_unix_timestamp(chrono::Utc::now().timestamp() + seconds as i64)?;
        target
            .disable_communication_until_datetime(&ctx.http, until)
            .await?;
    }
    modlogs::log_action(
        ctx,
        guild_id.get(),
        if remove { "Timeout removed" } else { "Timeout" },
        msg.author.id.get(),
        user.get(),
        &reason,
    )
    .await;
    community::say(
        ctx,
        msg.channel_id,
        format!(
            "{} for <@{}>. Reason: {}",
            if remove {
                "Timeout removed"
            } else {
                "Timeout applied"
            },
            user,
            reason
        ),
    )
    .await?;
    Ok(())
}

pub fn locked_overwrite(mut overwrite: PermissionOverwrite) -> PermissionOverwrite {
    overwrite.allow.remove(LOCK_MASK);
    overwrite.deny.insert(LOCK_MASK);
    overwrite
}

fn restored_overwrite(
    mut current: PermissionOverwrite,
    original: &ChannelLock,
) -> PermissionOverwrite {
    current.allow.remove(LOCK_MASK);
    current.deny.remove(LOCK_MASK);
    current.allow |= Permissions::from_bits_retain(original.allow) & LOCK_MASK;
    current.deny |= Permissions::from_bits_retain(original.deny) & LOCK_MASK;
    current
}

async fn lock(ctx: &Context, msg: &Message, unlock: bool) -> Result<()> {
    let guild = community::require(ctx, msg, Permissions::MANAGE_CHANNELS).await?;
    let manager = community::manager(ctx).await?;
    let _guard = manager.gate.lock().await;
    let mut state = community::load(guild)?;
    let channel = msg
        .channel_id
        .to_channel(&ctx.http)
        .await?
        .guild()
        .ok_or_else(|| anyhow::anyhow!("Use this in a server text channel."))?;
    ensure!(
        channel.kind == ChannelType::Text || channel.kind == ChannelType::News,
        "Locking is supported in text and announcement channels."
    );
    let everyone = PermissionOverwriteType::Role(RoleId::new(guild.get()));
    let existing = channel
        .permission_overwrites
        .iter()
        .find(|p| p.kind == everyone)
        .cloned();
    let overwrite = existing.clone().unwrap_or(PermissionOverwrite {
        kind: everyone,
        allow: Permissions::empty(),
        deny: Permissions::empty(),
    });
    if unlock {
        let original = state
            .channel_locks
            .get(&channel.id.get())
            .ok_or_else(|| anyhow::anyhow!("This channel has no saved NovaBot lock to restore."))?;
        let restored = restored_overwrite(overwrite, original);
        if !original.existed && restored.allow.is_empty() && restored.deny.is_empty() {
            channel.delete_permission(&ctx.http, everyone).await?;
        } else {
            channel.create_permission(&ctx.http, restored).await?;
        }
        state.channel_locks.remove(&channel.id.get());
        community::save(guild, &state)?;
    } else {
        ensure!(
            !state.channel_locks.contains_key(&channel.id.get()),
            "This channel is already locked by NovaBot."
        );
        state.channel_locks.insert(
            channel.id.get(),
            ChannelLock {
                existed: existing.is_some(),
                allow: overwrite.allow.bits(),
                deny: overwrite.deny.bits(),
            },
        );
        // Persist the restoration information before changing Discord permissions.
        community::save(guild, &state)?;
        if let Err(e) = channel
            .create_permission(&ctx.http, locked_overwrite(overwrite))
            .await
        {
            state.channel_locks.remove(&channel.id.get());
            community::save(guild, &state)?;
            return Err(e.into());
        }
    }
    community::say(ctx, msg.channel_id, if unlock { "Channel unlocked; previous sending permissions restored." } else { "Channel locked for @everyone. Explicit role/member overrides and administrators can still send." }).await?;
    modlogs::log_action_details(
        ctx,
        guild.get(),
        if unlock {
            "Channel unlocked"
        } else {
            "Channel locked"
        },
        Some(msg.author.id.get()),
        None,
        "Channel sending permissions changed",
        Some(msg.channel_id.get()),
        vec![],
    )
    .await;
    Ok(())
}

pub async fn execute(ctx: &Context, msg: &Message, command: &str, args: &[&str]) {
    let result = match command {
        "timeout" => timeout(ctx, msg, args, false).await,
        "untimeout" => timeout(ctx, msg, args, true).await,
        "lock" => lock(ctx, msg, false).await,
        "unlock" => lock(ctx, msg, true).await,
        _ => Ok(()),
    };
    if let Err(e) = result {
        eprintln!("Moderation {}: {:#}", command, e);
        let _ = community::say(
            ctx,
            msg.channel_id,
            format!("Could not complete that moderation action: {}", e),
        )
        .await;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn unlocking_restores_send_bits_without_erasing_other_changes() {
        let original = PermissionOverwrite {
            kind: PermissionOverwriteType::Role(RoleId::new(1)),
            allow: Permissions::SEND_MESSAGES,
            deny: Permissions::ATTACH_FILES,
        };
        let saved = ChannelLock {
            existed: true,
            allow: original.allow.bits(),
            deny: original.deny.bits(),
        };
        let mut locked = locked_overwrite(original);
        assert!(locked.deny.contains(Permissions::SEND_MESSAGES));
        locked.allow.insert(Permissions::READ_MESSAGE_HISTORY);
        let restored = restored_overwrite(locked, &saved);
        assert!(restored
            .allow
            .contains(Permissions::SEND_MESSAGES | Permissions::READ_MESSAGE_HISTORY));
        assert!(restored.deny.contains(Permissions::ATTACH_FILES));
        assert!(!restored.deny.contains(Permissions::SEND_MESSAGES));
    }
}
