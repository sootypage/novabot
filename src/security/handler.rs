use crate::security::{image_loader, settings::SecuritySettings, SecurityManager};
use anyhow::{ensure, Result};
use serenity::{model::channel::Message, prelude::Context};

const MAX_IMAGE_BYTES: usize = 10 * 1024 * 1024;

// True means moderation handled the message; stop commands, AI replies and XP.
pub async fn handle_message(ctx: &Context, msg: &Message) -> Result<bool> {
    scan(ctx, msg, true).await
}

pub async fn handle_edit(ctx: &Context, msg: &Message) -> Result<bool> {
    scan(ctx, msg, false).await
}

async fn scan(ctx: &Context, msg: &Message, count_spam: bool) -> Result<bool> {
    let Some(guild_id) = msg.guild_id else {
        return Ok(false);
    };
    if msg.author.bot {
        return Ok(false);
    }
    let manager = {
        let data = ctx.data.read().await;
        data.get::<SecurityManager>().cloned()
    };
    let Some(manager) = manager else {
        return Ok(false);
    };
    let settings = manager.load_settings(guild_id.get())?;
    // A filter must not prevent an authorized manager from changing that filter.
    if is_security_command(&msg.content)
        && crate::community::permissions(ctx, guild_id, msg.author.id, msg.channel_id)
            .await
            .is_ok_and(|permissions| permissions.manage_guild())
    {
        return Ok(false);
    }
    let member_roles = match &msg.member {
        Some(member) => member.roles.clone(),
        None => guild_id
            .member(&ctx.http, msg.author.id)
            .await
            .map(|member| member.roles)
            .unwrap_or_default(),
    };
    if settings.exempt_users.contains(&msg.author.id.get())
        || member_roles
            .iter()
            .any(|role| settings.exempt_roles.contains(&role.get()))
    {
        return Ok(false);
    }
    // Staff may legitimately post rapidly. Explicit exemptions above apply to all scans.
    let is_staff = ctx.cache.guild(guild_id).is_some_and(|guild| {
        guild.owner_id == msg.author.id
            || guild.roles.iter().any(|(id, role)| {
                (id.get() == guild_id.get() || member_roles.contains(id))
                    && role.permissions.intersects(
                        serenity::all::Permissions::ADMINISTRATOR
                            | serenity::all::Permissions::MANAGE_MESSAGES,
                    )
            })
    });
    if settings.anti_spam_enabled && !is_staff {
        let excessive_mentions = msg.mentions.len() + msg.mention_roles.len() >= 8;
        let spam = count_spam
            && manager.spam_tracker.lock().await.record(
                guild_id.get(),
                msg.author.id.get(),
                &msg.content,
                std::time::Instant::now(),
            );
        if excessive_mentions || spam {
            moderate(
                ctx,
                msg,
                if excessive_mentions {
                    "Mass mentions detected"
                } else {
                    "Message spam detected"
                },
                Some(600),
                &settings,
            )
            .await;
            return Ok(true);
        }
    }

    // Text filtering is independent of the image-scanning switch and downloads.
    let content = msg.content.to_lowercase();
    let reason = if settings
        .blocked_links
        .iter()
        .any(|s| !s.is_empty() && content.contains(&s.to_lowercase()))
    {
        Some("Blocked link detected")
    } else if settings
        .blocked_words
        .iter()
        .any(|s| !s.is_empty() && content.contains(&s.to_lowercase()))
    {
        Some("Blocked word detected")
    } else {
        None
    };
    if let Some(reason) = reason {
        moderate(ctx, msg, reason, None, &settings).await;
        return Ok(true);
    }

    if !settings.scam_image_detection_enabled
        || manager
            .image_detector
            .lock()
            .await
            .reference_hashes
            .is_empty()
    {
        return Ok(false);
    }
    for attachment in &msg.attachments {
        let is_image = attachment
            .content_type
            .as_ref()
            .is_some_and(|ct| ct.starts_with("image/"))
            || image_loader::supported_image(&attachment.filename);
        if !is_image || attachment.size as usize > MAX_IMAGE_BYTES {
            continue;
        }
        let result = async {
            let mut response = manager
                .http
                .get(&attachment.url)
                .send()
                .await?
                .error_for_status()?;
            if let Some(length) = response.content_length() {
                ensure!(
                    length <= MAX_IMAGE_BYTES as u64,
                    "Image download exceeds 10 MiB"
                );
            }
            let mut bytes = Vec::new();
            while let Some(chunk) = response.chunk().await? {
                ensure!(
                    bytes.len() + chunk.len() <= MAX_IMAGE_BYTES,
                    "Image download exceeds 10 MiB"
                );
                bytes.extend_from_slice(&chunk);
            }
            let detector = manager.image_detector.clone();
            tokio::task::spawn_blocking(move || -> Result<bool> {
                let image = image_loader::decode_image(&bytes)?;
                Ok(detector.blocking_lock().is_match(&image, 10))
            })
            .await?
        }
        .await;
        match result {
            Ok(true) => {
                moderate(ctx, msg, "Scam image detected", Some(7 * 86400), &settings).await;
                return Ok(true);
            }
            Ok(false) => {}
            Err(e) => eprintln!(
                "Could not scan attachment {} in server {}: {}",
                attachment.id, guild_id, e
            ),
        }
    }
    Ok(false)
}

async fn moderate(
    ctx: &Context,
    msg: &Message,
    reason: &str,
    timeout: Option<i64>,
    settings: &SecuritySettings,
) {
    let mut actions = Vec::new();
    match msg.delete(&ctx.http).await {
        Ok(()) => actions.push("Message deleted".to_string()),
        Err(e) => {
            eprintln!("Security message deletion failed: {}", e);
            actions.push("Message deletion failed (check Manage Messages permission)".to_string());
        }
    }
    if let Some(seconds) = timeout {
        let result = async {
            let guild_id = msg
                .guild_id
                .ok_or_else(|| anyhow::anyhow!("Missing server"))?;
            let mut member = guild_id.member(&ctx.http, msg.author.id).await?;
            let until = serenity::model::Timestamp::from_unix_timestamp(
                (chrono::Utc::now() + chrono::Duration::seconds(seconds)).timestamp(),
            )?;
            member
                .disable_communication_until_datetime(&ctx.http, until)
                .await?;
            Ok::<(), anyhow::Error>(())
        }
        .await;
        match result {
            Ok(()) => actions.push(format!("User timed out for {} seconds", seconds)),
            Err(e) => {
                eprintln!("Security timeout failed: {}", e);
                actions.push(
                    "Timeout failed (check Moderate Members permission and role hierarchy)"
                        .to_string(),
                );
            }
        }
    }
    // A broken log channel must never prevent deletion or timeout.
    if let Some(id) = settings.log_channel_id {
        let text = format!(
            "Security alert\nUser: {} ({})\nChannel: <#{}>\nReason: {}\nAction: {}",
            msg.author.name,
            msg.author.id,
            msg.channel_id,
            reason,
            actions.join("; ")
        );
        let message = serenity::builder::CreateMessage::new()
            .content(text)
            .allowed_mentions(serenity::builder::CreateAllowedMentions::new());
        if let Err(e) = serenity::model::id::ChannelId::new(id)
            .send_message(&ctx.http, message)
            .await
        {
            eprintln!("Security log delivery failed: {}", e);
        }
    }
}

fn is_security_command(content: &str) -> bool {
    ["!", ",", ".", "?"].iter().any(|prefix| {
        content
            .strip_prefix(prefix)
            .and_then(|rest| rest.split_whitespace().next())
            .is_some_and(|command| command.eq_ignore_ascii_case("security"))
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn filter_configuration_is_recognized_only_as_an_exact_command() {
        for command in [
            "!security unblockword test",
            ",SECURITY status",
            ". security status",
            "?security",
        ] {
            assert!(is_security_command(command));
        }
        for message in [
            "security",
            "!securityfake",
            "hello !security",
            "!poll | security",
        ] {
            assert!(!is_security_command(message));
        }
    }
}
