use chrono::Utc;

use serenity::{
    model::id::ChannelId,
    prelude::*,
};

use crate::commands::server::settings::ServerSettings;
use crate::storage;

pub async fn log_action(
    ctx: &Context,
    guild_id: u64,
    action: &str,
    moderator_id: u64,
    target_id: u64,
    reason: &str,
) {
    let settings: ServerSettings =
        match storage::load_json(
            guild_id,
            "settings.json",
        ) {
            Ok(Some(settings)) => settings,

            Ok(None) => ServerSettings::default(),

            Err(error) => {
                eprintln!(
                    "Failed to load mod-log settings for server {}: {:?}",
                    guild_id,
                    error
                );

                return;
            }
        };

    if !settings.logging_enabled {
        return;
    }

    let channel_id = match settings.logging_channel {
        Some(channel_id) => {
            ChannelId::new(channel_id)
        }

        None => {
            eprintln!(
                "Mod logging is enabled but no logging channel is configured for server {}.",
                guild_id
            );

            return;
        }
    };

    let timestamp = Utc::now().to_rfc3339();

    let message = format!(
        "🛡️ **Moderation Log**\n\n\
         **Action:** {}\n\
         **Moderator:** <@{}>\n\
         **Target:** <@{}>\n\
         **Reason:** {}\n\
         **Time:** {}",
        action,
        moderator_id,
        target_id,
        reason,
        timestamp
    );

    if let Err(error) =
        channel_id.say(&ctx.http, message).await
    {
        eprintln!(
            "Failed to send mod-log message for server {}: {:?}",
            guild_id,
            error
        );
    }
}