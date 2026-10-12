use serenity::{
    builder::{CreateEmbed, CreateMessage},
    model::channel::Message,
    prelude::*,
};

use std::collections::HashMap;

pub async fn execute(ctx: &Context, msg: &Message, _args: &[&str]) {
    let guild_id = match msg.guild_id {
        Some(id) => id,
        None => {
            let embed = CreateEmbed::new()
                .title("❌ Server Only")
                .description("This command can only be used inside a server.")
                .color(0xED4245);

            let _ = msg
                .channel_id
                .send_message(&ctx.http, CreateMessage::new().add_embed(embed))
                .await;
            return;
        }
    };

    let guild = match guild_id.to_partial_guild(&ctx.http).await {
        Ok(guild) => guild,
        Err(error) => {
            eprintln!("[ServerInfo] Failed to fetch server: {:?}", error);

            let embed = CreateEmbed::new()
                .title("❌ Error")
                .description("I couldn't retrieve the server information.")
                .color(0xED4245);

            let _ = msg
                .channel_id
                .send_message(&ctx.http, CreateMessage::new().add_embed(embed))
                .await;
            return;
        }
    };

    let channels: HashMap<_, _> = match guild.channels(&ctx.http).await {
        Ok(channels) => channels,
        Err(error) => {
            eprintln!("[ServerInfo] Failed to fetch channels: {:?}", error);
            HashMap::new()
        }
    };

    let member_count = guild
        .approximate_member_count
        .map(|count| count.to_string())
        .unwrap_or_else(|| "Unavailable".to_string());

    let mut embed = CreateEmbed::new()
        .title(format!("🏠 {}", guild.name))
        .description("Here is an overview of this Discord server.")
        .field("🆔 Server ID", format!("`{}`", guild.id.get()), true)
        .field("👑 Owner", format!("<@{}>", guild.owner_id.get()), true)
        .field("👥 Members", member_count, true)
        .field("💬 Channels", channels.len().to_string(), true)
        .field("🎭 Roles", guild.roles.len().to_string(), true)
        .field("🛠️ Requested by", msg.author.name.clone(), true)
        .color(0x5865F2)
        .footer(serenity::builder::CreateEmbedFooter::new(
            format!("Server ID: {}", guild.id.get()),
        ))
        .timestamp(serenity::model::Timestamp::now());

    if let Some(icon_url) = guild.icon_url() {
        embed = embed.thumbnail(icon_url);
    }

    if let Err(error) = msg
        .channel_id
        .send_message(&ctx.http, CreateMessage::new().add_embed(embed))
        .await
    {
        eprintln!("[ServerInfo] Failed to send embed: {:?}", error);
    }
}