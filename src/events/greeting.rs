use serenity::{
    model::guild::Member,
    prelude::*,
};

use crate::{
    commands::server::settings::ServerSettings,
    storage,
};

pub async fn member_joined(
    ctx: &Context,
    member: &Member,
) {
    let guild_id = member.guild_id;

    let settings: ServerSettings =
        match storage::load_json(
            guild_id.get(),
            "settings.json",
        ) {
            Ok(Some(settings)) => settings,

            Ok(None) => ServerSettings::default(),

            Err(error) => {
                eprintln!(
                    "Failed to load greeting settings for server {}: {:?}",
                    guild_id.get(),
                    error
                );

                return;
            }
        };

    // ==========================================
    // WELCOME MESSAGE
    // ==========================================

    if settings.welcome_enabled {
        if let Some(channel_id) =
            settings.welcome_channel
        {
            let channel_id =
                serenity::model::id::ChannelId::new(
                    channel_id,
                );

            let guild = match guild_id
                .to_partial_guild(&ctx.http)
                .await
            {
                Ok(guild) => guild,

                Err(error) => {
                    eprintln!(
                        "Failed to get guild information for server {}: {:?}",
                        guild_id.get(),
                        error
                    );

                    return;
                }
            };

            let member_count =
                guild.approximate_member_count
                    .unwrap_or(0);

            let server_name = guild.name;

            let mut message =
                settings.welcome_message.clone();

            message = message.replace(
                "{user}",
                &format!(
                    "<@{}>",
                    member.user.id.get()
                ),
            );

            message = message.replace(
                "{username}",
                &member.user.name,
            );

            message = message.replace(
                "{server}",
                &server_name,
            );

            message = message.replace(
                "{member_count}",
                &member_count.to_string(),
            );

            if let Err(error) =
                channel_id
                    .say(&ctx.http, message)
                    .await
            {
                eprintln!(
                    "Failed to send welcome message for server {}: {:?}",
                    guild_id.get(),
                    error
                );
            }
        }
    }

    // ==========================================
    // VERIFICATION MESSAGE
    // ==========================================

    if settings.verification_enabled {
        if let Some(channel_id) =
            settings.verification_channel
        {
            let channel_id =
                serenity::model::id::ChannelId::new(
                    channel_id,
                );

            let message =
                settings
                    .verification_message
                    .replace(
                        "{user}",
                        &format!(
                            "<@{}>",
                            member.user.id.get()
                        ),
                    )
                    .replace(
                        "{username}",
                        &member.user.name,
                    );

            if let Err(error) =
                channel_id
                    .say(&ctx.http, message)
                    .await
            {
                eprintln!(
                    "Failed to send verification message for server {}: {:?}",
                    guild_id.get(),
                    error
                );
            }
        }
    }
}