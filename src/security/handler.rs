use crate::security::SecurityManager;
use anyhow::Result;
use serenity::{model::channel::Message, prelude::Context};

pub async fn handle_message(ctx: &Context, msg: &Message) -> Result<bool> {
    let guild_id = match msg.guild_id {
        Some(id) => id,
        None => return Ok(false),
    };

    let manager = {
        let data = ctx.data.read().await;
        data.get::<SecurityManager>().cloned()
    };

    let manager = match manager {
        Some(m) => m,
        None => return Ok(false),
    };

    let settings = super::load_settings(guild_id.get())?;

    let member = match msg.member.as_ref() {
        Some(m) => m,
        None => return Ok(false),
    };

    if settings.exempt_users.contains(&msg.author.id.get()) || is_exempt(member, &settings) {
        return Ok(false);
    }

    if msg.author.bot {
        return Ok(false);
    }

    for attachment in msg
        .attachments
        .iter()
        .filter(|_| settings.scam_image_detection_enabled)
    {
        let image_attachment = attachment
            .content_type
            .as_deref()
            .is_some_and(|kind| kind.starts_with("image/"))
            || std::path::Path::new(&attachment.filename)
                .extension()
                .and_then(|ext| ext.to_str())
                .is_some_and(|ext| {
                    ["jpg", "jpeg", "png", "webp", "gif"]
                        .iter()
                        .any(|kind| ext.eq_ignore_ascii_case(kind))
                });
        if image_attachment && attachment.size <= 8 * 1024 * 1024 {
            if let Ok(response) = reqwest::get(&attachment.url).await {
                let Ok(image_bytes) = response.bytes().await else {
                    continue;
                };
                if let Ok(image) = image::load_from_memory(&image_bytes) {
                    let detector = manager.image_detector.lock().await;
                    if detector.is_match(&image, 10) {
                        drop(detector);
                        msg.delete(&ctx.http).await?;

                        let timeout_duration = std::time::Duration::from_secs(7 * 24 * 60 * 60);
                        let future_date = serenity::model::Timestamp::from_unix_timestamp(
                            (chrono::Utc::now()
                                + chrono::Duration::seconds(timeout_duration.as_secs() as i64))
                            .timestamp(),
                        )
                        .unwrap();
                        let timed_out = match guild_id.member(&ctx.http, msg.author.id).await {
                            Ok(mut member) => member
                                .disable_communication_until_datetime(&ctx.http, future_date)
                                .await
                                .is_ok(),
                            Err(_) => false,
                        };
                        let action = if timed_out {
                            "Message deleted and user timed out for 7 days"
                        } else {
                            "Message deleted. Discord did not apply the timeout."
                        };
                        if let Err(error) =
                            log_security_action(ctx, msg, "Scam image detected", action, &settings)
                                .await
                        {
                            eprintln!("Couldn't log blocked scam image: {error:#}");
                        }
                        return Ok(true);
                    }
                }
            }
        }
    }

    let content_lower = msg.content.to_lowercase();

    for blocked_link in &settings.blocked_links {
        if content_lower.contains(blocked_link) {
            msg.delete(&ctx.http).await?;
            if let Err(error) = log_security_action(
                ctx,
                msg,
                "Blocked link detected",
                "Message deleted",
                &settings,
            )
            .await
            {
                eprintln!("Couldn't log blocked link: {error:#}");
            }
            return Ok(true);
        }
    }

    for blocked_word in &settings.blocked_words {
        if content_lower.contains(blocked_word) {
            msg.delete(&ctx.http).await?;
            if let Err(error) = log_security_action(
                ctx,
                msg,
                "Blocked word detected",
                "Message deleted",
                &settings,
            )
            .await
            {
                eprintln!("Couldn't log blocked word: {error:#}");
            }
            return Ok(true);
        }
    }

    Ok(false)
}

fn is_exempt(
    member: &serenity::model::guild::PartialMember,
    settings: &crate::security::settings::SecuritySettings,
) -> bool {
    if let Some(user) = &member.user {
        if settings.exempt_users.contains(&user.id.get()) {
            return true;
        }
    }

    for role_id in &member.roles {
        if settings.exempt_roles.contains(&role_id.get()) {
            return true;
        }
    }

    false
}

async fn log_security_action(
    ctx: &Context,
    msg: &Message,
    reason: &str,
    action: &str,
    settings: &crate::security::settings::SecuritySettings,
) -> Result<()> {
    if let Some(guild) = msg.guild_id {
        crate::commands::community::staff::record_incident(guild.get(), msg, reason, action)
            .await?;
    }
    if let Some(log_channel_id) = settings.log_channel_id {
        let channel = serenity::model::id::ChannelId::new(log_channel_id);

        let log_message = format!(
            "🚨 **Security Alert**\n\
             **User:** {} ({})\n\
             **Channel:** <#{}>\n\
             **Reason:** {}\n\
             **Action:** {}",
            msg.author.name, msg.author.id, msg.channel_id, reason, action
        );

        channel.say(&ctx.http, log_message).await?;
    }

    Ok(())
}
