use serenity::{
    builder::{CreateEmbed, CreateMessage},
    model::{
        guild::Member,
        id::ChannelId,
        Timestamp,
    },
    prelude::*,
};

use crate::{
    commands::server::settings::ServerSettings,
    storage,
};

pub async fn member_joined(ctx: &Context, member: &Member) {
    let guild_id = member.guild_id;
    let guild_id_number = guild_id.get();

    let settings: ServerSettings =
        match storage::load_json(guild_id_number, "settings.json") {
            Ok(Some(settings)) => settings,
            Ok(None) => ServerSettings::default(),
            Err(error) => {
                eprintln!(
                    "[Welcome] Failed to load settings for server {}: {:?}",
                    guild_id_number, error
                );
                return;
            }
        };

    // Fetch server information once for both messages.
    let guild = match guild_id.to_partial_guild(&ctx.http).await {
        Ok(guild) => guild,
        Err(error) => {
            eprintln!(
                "[Welcome] Failed to fetch server {}: {:?}",
                guild_id_number, error
            );
            return;
        }
    };

    let server_name = guild.name.clone();

    let member_count = guild
        .approximate_member_count
        .map(|count| count.to_string())
        .unwrap_or_else(|| "Unknown".to_string());

    let username = member.user.name.clone();
    let mention = format!("<@{}>", member.user.id.get());

    // ==========================================
    // WELCOME EMBED
    // ==========================================

    if settings.welcome_enabled {
        if let Some(channel_id) = settings.welcome_channel {
            let channel_id = ChannelId::new(channel_id);

            let description = settings
                .welcome_message
                .replace("{user}", &mention)
                .replace("{username}", &username)
                .replace("{server}", &server_name)
                .replace("{member_count}", &member_count);

            let mut embed = CreateEmbed::new()
                .title("🎉 Welcome to the server!")
                .description(description)
                .field("👤 New Member", mention.clone(), true)
                .field("👥 Members", member_count.clone(), true)
                .field("📅 Account Created", {
                    let created = member.user.id.created_at();
                    format!("<t:{}:D>", created.unix_timestamp())
                }, true)
                .color(0x57F287)
                .timestamp(Timestamp::now())
                .footer(
                    serenity::builder::CreateEmbedFooter::new(
                        format!("Welcome to {}", server_name),
                    ),
                );

            embed = embed
                .thumbnail(member.user.face());

            if let Some(icon_url) = guild.icon_url() {
                embed = embed.image(icon_url);
            }

            let message = CreateMessage::new()
                .content(&mention)
                .add_embed(embed);

            if let Err(error) = channel_id
                .send_message(&ctx.http, message)
                .await
            {
                eprintln!(
                    "[Welcome] Failed to send welcome embed in server {}: {:?}",
                    guild_id_number, error
                );
            }
        }
    }

    // ==========================================
    // VERIFICATION EMBED
    // ==========================================

    if settings.verification_enabled {
        if let Some(channel_id) = settings.verification_channel {
            let channel_id = ChannelId::new(channel_id);

            let description = settings
                .verification_message
                .replace("{user}", &mention)
                .replace("{username}", &username)
                .replace("{server}", &server_name)
                .replace("{member_count}", &member_count);

            let embed = CreateEmbed::new()
                .title("🛡️ Member Verification")
                .description(description)
                .thumbnail(member.user.face())
                .field("👤 Member", mention, true)
                .field("📌 Status", "Awaiting verification", true)
                .color(0xFEE75C)
                .footer(
                    serenity::builder::CreateEmbedFooter::new(
                        format!("Verification • {}", server_name),
                    ),
                )
                .timestamp(Timestamp::now());

            let message = CreateMessage::new()
                .add_embed(embed);

            if let Err(error) = channel_id
                .send_message(&ctx.http, message)
                .await
            {
                eprintln!(
                    "[Verification] Failed to send verification embed in server {}: {:?}",
                    guild_id_number, error
                );
            }
        }
    }
}