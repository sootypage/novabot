use crate::security::{image_loader, settings::SecuritySettings, SecurityManager};
use anyhow::{ensure, Result};
use serenity::{model::channel::Message, prelude::Context};

const MAX_IMAGE_BYTES: usize = 10 * 1024 * 1024;

// True means moderation handled the message; stop commands, AI replies and XP.
pub async fn handle_message(ctx: &Context, msg: &Message) -> Result<bool> {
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
    if settings.exempt_users.contains(&msg.author.id.get())
        || msg.member.as_ref().is_some_and(|member| {
            member
                .roles
                .iter()
                .any(|role| settings.exempt_roles.contains(&role.get()))
        })
    {
        return Ok(false);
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
        moderate(ctx, msg, reason, false, &settings).await;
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
                moderate(ctx, msg, "Scam image detected", true, &settings).await;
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
    timeout: bool,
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
    if timeout {
        let result = async {
            let guild_id = msg
                .guild_id
                .ok_or_else(|| anyhow::anyhow!("Missing server"))?;
            let mut member = guild_id.member(&ctx.http, msg.author.id).await?;
            let until = serenity::model::Timestamp::from_unix_timestamp(
                (chrono::Utc::now() + chrono::Duration::days(7)).timestamp(),
            )?;
            member
                .disable_communication_until_datetime(&ctx.http, until)
                .await?;
            Ok::<(), anyhow::Error>(())
        }
        .await;
        match result {
            Ok(()) => actions.push("User timed out for 7 days".to_string()),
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
