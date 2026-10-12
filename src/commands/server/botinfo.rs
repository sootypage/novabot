use serenity::{
    builder::{CreateEmbed, CreateMessage},
    model::channel::Message,
    prelude::*,
};

use std::time::SystemTime;

pub struct BotStats {
    pub start_time: SystemTime,
}

impl TypeMapKey for BotStats {
    type Value = std::sync::Arc<BotStats>;
}

pub async fn execute(ctx: &Context, msg: &Message, _args: &[&str]) {
    let bot_user = match ctx.http.get_current_user().await {
        Ok(user) => user,
        Err(error) => {
            eprintln!("[BotInfo] Failed to fetch bot user: {:?}", error);

            let embed = CreateEmbed::new()
                .title("❌ Error")
                .description("I couldn't retrieve the bot information.")
                .color(0xED4245);

            let _ = msg
                .channel_id
                .send_message(&ctx.http, CreateMessage::new().add_embed(embed))
                .await;
            return;
        }
    };

    let guild_ids = ctx.cache.guilds();
    let guild_count = guild_ids.len();

    let mut total_members = 0usize;

    for guild_id in guild_ids {
        if let Some(guild) = ctx.cache.guild(guild_id) {
            total_members += guild.member_count as usize;
        }
    }

    // Calculate uptime
    let uptime = {
        let data = ctx.data.read().await;
        if let Some(stats) = data.get::<BotStats>() {
            let duration = stats.start_time.elapsed().unwrap_or_default();
            let seconds = duration.as_secs();
            let minutes = seconds / 60;
            let hours = minutes / 60;
            let days = hours / 24;

            if days > 0 {
                format!("{}d {}h {}m {}s", days, hours % 24, minutes % 60, seconds % 60)
            } else if hours > 0 {
                format!("{}h {}m {}s", hours, minutes % 60, seconds % 60)
            } else if minutes > 0 {
                format!("{}m {}s", minutes, seconds % 60)
            } else {
                format!("{}s", seconds)
            }
        } else {
            "Unknown".to_string()
        }
    };

    let embed = CreateEmbed::new()
        .title("🤖 NovaBot Information")
        .description("Your server companion for moderation, music and more.")
        .thumbnail(bot_user.face())
        .field("🤖 Bot", bot_user.name.clone(), true)
        .field("🆔 Bot ID", format!("`{}`", bot_user.id.get()), true)
        .field("📦 Version", "`0.1.0`", true)
        .field("🌐 Servers", guild_count.to_string(), true)
        .field("👥 Cached Members", total_members.to_string(), true)
        .field("⏱️ Uptime", uptime, true)
        .field(
            "🛡️ Moderation",
            "• Ban, kick and unban\n\
             • Warnings and warning history\n\
             • Server settings",
            true,
        )
        .field(
            "🎵 Music",
            "• Play songs and playlists\n\
             • Pause, resume and skip\n\
             • Queue and now playing\n\
             • Volume controls",
            true,
        )
        .field(
            "💰 Economy",
            "• Balances and payments\n\
             • Daily rewards and work\n\
             • Deposits and withdrawals\n\
             • Leaderboard",
            true,
        )
        .field(
            "📊 Leveling",
            "• XP and leveling system\n\
             • Rank cards\n\
             • Level up notifications",
            true,
        )
        .field(
            "🔒 Security",
            "• Anti-raid, anti-spam, anti-nuke\n\
             • Scam image detection\n\
             • Link and word blocking",
            true,
        )
        .field("⌨️ Prefixes", "`!` `,` `.` `?`", false)
        .color(0x5865F2)
        .footer(serenity::builder::CreateEmbedFooter::new(
            format!("Requested by {}", msg.author.name),
        ))
        .timestamp(serenity::model::Timestamp::now());

    if let Err(error) = msg
        .channel_id
        .send_message(&ctx.http, CreateMessage::new().add_embed(embed))
        .await
    {
        eprintln!("[BotInfo] Failed to send embed: {:?}", error);
    }
}