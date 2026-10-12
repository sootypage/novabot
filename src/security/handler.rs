use crate::security::SecurityManager;
use anyhow::Result;
use serenity::{
    model::channel::Message,
    prelude::Context,
};

pub async fn handle_message(ctx: &Context, msg: &Message) -> Result<()> {
    let guild_id = match msg.guild_id {
        Some(id) => id,
        None => return Ok(()),
    };

    let manager = {
        let data = ctx.data.read().await;
        data.get::<SecurityManager>().cloned()
    };

    let manager = match manager {
        Some(m) => m,
        None => return Ok(()),
    };

    manager.load_settings(guild_id.get()).await;

    let settings = manager.settings.read().await;

    if !settings.scam_image_detection_enabled {
        return Ok(());
    }

    let member = match msg.member.as_ref() {
        Some(m) => m,
        None => return Ok(()),
    };

    if is_exempt(member, &settings) {
        return Ok(());
    }

    if msg.author.bot {
        return Ok(());
    }

    for attachment in &msg.attachments {
        if attachment.content_type.as_ref().map_or(false, |ct| ct.starts_with("image/")) {
            if let Ok(image_bytes) = reqwest::get(&attachment.url).await?.bytes().await {
                if let Ok(image) = image::load_from_memory(&image_bytes) {
                    let detector = manager.image_detector.lock().await;
                    if detector.is_match(&image, 10) {
                        drop(detector);
                        log_security_action(ctx, msg, "Scam image detected", "Message deleted & user timed out for 7 days", &settings).await?;

                        msg.delete(&ctx.http).await?;

                        let timeout_duration = std::time::Duration::from_secs(7 * 24 * 60 * 60);
                        let future_date = serenity::model::Timestamp::from_unix_timestamp((chrono::Utc::now() + chrono::Duration::seconds(timeout_duration.as_secs() as i64)).timestamp()).unwrap();
                        if let Ok(mut member) = msg.guild_id.unwrap().member(&ctx.http, msg.author.id).await {
                            let _ = member.disable_communication_until_datetime(&ctx.http, future_date).await;
                        }

                        return Ok(());
                    }
                }
            }
        }
    }

    let content_lower = msg.content.to_lowercase();

    for blocked_link in &settings.blocked_links {
        if content_lower.contains(blocked_link) {
            log_security_action(ctx, msg, "Blocked link detected", "Message deleted", &settings).await?;
            msg.delete(&ctx.http).await?;
            return Ok(());
        }
    }

    for blocked_word in &settings.blocked_words {
        if content_lower.contains(blocked_word) {
            log_security_action(ctx, msg, "Blocked word detected", "Message deleted", &settings).await?;
            msg.delete(&ctx.http).await?;
            return Ok(());
        }
    }

    Ok(())
}

fn is_exempt(member: &serenity::model::guild::PartialMember, settings: &crate::security::settings::SecuritySettings) -> bool {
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
    if let Some(log_channel_id) = settings.log_channel_id {
        let channel = serenity::model::id::ChannelId::new(log_channel_id);

        let log_message = format!(
            "🚨 **Security Alert**\n\
             **User:** {} ({})\n\
             **Channel:** <#{}>\n\
             **Reason:** {}\n\
             **Action:** {}",
            msg.author.name,
            msg.author.id,
            msg.channel_id,
            reason,
            action
        );

        channel.say(&ctx.http, log_message).await?;
    }

    Ok(())
}
