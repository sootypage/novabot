pub mod commands;
pub mod storage;

use anyhow::Result;
use rand::Rng;
use serenity::all::*;
use std::collections::BTreeSet;
static ROLE_SYNC: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

pub async fn handle_message(ctx: &Context, msg: &Message) -> Result<()> {
    let Some(guild) = msg.guild_id else {
        return Ok(());
    };
    let now = chrono::Utc::now().timestamp();
    let (enabled, old_level, new_level, settings, needs_sync) =
        storage::transaction(guild.get(), Some(msg.author.id.get()), |data| {
            data.settings.validate()?;
            let settings = data.settings.clone();
            let user = data.users.get_mut(&msg.author.id.to_string()).unwrap();
            let old = storage::level_from_xp(user.xp);
            if settings.enabled {
                user.messages = user.messages.saturating_add(1);
                if user
                    .last_xp_gain
                    .is_none_or(|last| now >= last.saturating_add(settings.cooldown_seconds as i64))
                {
                    user.xp = user.xp.saturating_add(
                        rand::thread_rng().gen_range(settings.xp_min..=settings.xp_max),
                    );
                    user.last_xp_gain = Some(now);
                }
            }
            user.level = storage::level_from_xp(user.xp);
            Ok((
                settings.enabled,
                old,
                user.level,
                settings.clone(),
                user.reward_revision != settings.revision || user.level > old,
            ))
        })?;
    if !enabled {
        return Ok(());
    }
    if needs_sync {
        if let Err(error) = sync_roles(ctx, guild, msg.author.id).await {
            eprintln!("Level rewards {} / {}: {:#}", guild, msg.author.id, error);
        }
    }
    if new_level > old_level && settings.announcements {
        let channel = settings
            .announcement_channel
            .map(ChannelId::new)
            .unwrap_or(msg.channel_id);
        let _ = crate::community::say(
            ctx,
            channel,
            format!("<@{}> reached **Level {}**!", msg.author.id, new_level),
        )
        .await;
    }
    Ok(())
}

pub async fn sync_roles(ctx: &Context, guild: GuildId, user_id: UserId) -> Result<()> {
    let _role_guard = ROLE_SYNC.lock().await;
    let data = storage::read(guild.get())?;
    if !data.settings.enabled {
        return Ok(());
    }
    let Some(user) = data.users.get(&user_id.to_string()) else {
        return Ok(());
    };
    let desired = data.settings.desired_roles(storage::level_from_xp(user.xp));
    let remove: BTreeSet<_> = if data.settings.stack_rewards {
        BTreeSet::new()
    } else {
        user.awarded_roles.difference(&desired).copied().collect()
    };
    // Do not make API requests when no rewards have ever been configured or granted.
    if desired.is_empty() && remove.is_empty() {
        storage::transaction(guild.get(), None, |current| {
            if current.settings.revision == data.settings.revision {
                current
                    .users
                    .get_mut(&user_id.to_string())
                    .unwrap()
                    .reward_revision = data.settings.revision;
            }
            Ok(())
        })?;
        return Ok(());
    }
    let member = guild.member(&ctx.http, user_id).await?;
    if member.user.bot {
        return Ok(());
    }
    let mut added = BTreeSet::new();
    let mut removed = BTreeSet::new();
    let mut errors = Vec::new();
    for &role in &desired {
        match crate::community::reaction_roles::validate_role(ctx, guild, RoleId::new(role), None)
            .await
        {
            Ok(()) => {
                if member.roles.contains(&RoleId::new(role)) {
                    continue;
                }
                match member.add_role(&ctx.http, role).await {
                    Ok(()) => {
                        added.insert(role);
                    }
                    Err(e) => errors.push(e.to_string()),
                }
            }
            Err(e) => errors.push(format!("Role {}: {}", role, e)),
        }
    }
    // Keep lower earned roles if a new higher role could not be granted.
    if errors.is_empty() {
        for role in remove {
            match member.remove_role(&ctx.http, role).await {
                Ok(()) => {
                    removed.insert(role);
                }
                Err(e) => errors.push(e.to_string()),
            }
        }
    }
    storage::transaction(guild.get(), None, |current| {
        let user = current.users.get_mut(&user_id.to_string()).unwrap();
        user.awarded_roles.extend(added);
        for role in removed {
            user.awarded_roles.remove(&role);
        }
        if errors.is_empty()
            && current.settings.revision == data.settings.revision
            && storage::level_from_xp(user.xp)
                == storage::level_from_xp(data.users[&user_id.to_string()].xp)
        {
            user.reward_revision = data.settings.revision;
        }
        Ok(())
    })?;
    anyhow::ensure!(errors.is_empty(), "{}", errors.join("; "));
    Ok(())
}
