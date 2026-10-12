use serenity::{
    builder::{CreateEmbed, CreateMessage},
    model::channel::Message,
    prelude::*,
};

use super::storage;

pub async fn execute_rank(ctx: &Context, msg: &Message, args: &[&str]) {
    let user_id = if let Some(user) = msg.mentions.first() {
        user.id.get()
    } else if let Some(id) = args.first().and_then(|s| {
        s.trim_matches(|c| c == '<' || c == '@' || c == '!' || c == '>').parse::<u64>().ok()
    }) {
        id
    } else {
        msg.author.id.get()
    };

    let user_data = storage::load_user(user_id);
    let level = storage::level_from_xp(user_data.xp);
    let xp_to_next = storage::xp_to_next_level(user_data.xp);
    let xp_for_current = storage::xp_for_level(level);

    let progress = if xp_to_next > 0 {
        ((user_data.xp - xp_for_current) as f64 / xp_to_next as f64 * 100.0) as u64
    } else {
        100
    };

    let progress_bar = "▓".repeat((progress / 10) as usize) + &"░".repeat(10 - (progress / 10) as usize);

    let embed = CreateEmbed::new()
        .title("📊 Rank")
        .description(format!(
            "<@{}>'s Level Progress",
            user_id
        ))
        .field("Level", format!("**Level {}**", level), true)
        .field("Total XP", format!("**{} XP**", user_data.xp), true)
        .field("Messages", format!("**{}**", user_data.messages), true)
        .field("XP to Next Level", format!("**{} XP**", xp_to_next), true)
        .field("Progress", format!("{} **{}%**", progress_bar, progress), false)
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
        eprintln!("[Rank] Failed to send rank embed: {:?}", error);
    }
}

pub async fn execute_level(ctx: &Context, msg: &Message, args: &[&str]) {
    let user_id = if let Some(user) = msg.mentions.first() {
        user.id.get()
    } else if let Some(id) = args.first().and_then(|s| {
        s.trim_matches(|c| c == '<' || c == '@' || c == '!' || c == '>').parse::<u64>().ok()
    }) {
        id
    } else {
        msg.author.id.get()
    };

    let user_data = storage::load_user(user_id);
    let level = storage::level_from_xp(user_data.xp);
    let xp_to_next = storage::xp_to_next_level(user_data.xp);

    let _ = msg.channel_id.say(
        &ctx.http,
        format!(
            "🎮 <@{}> is **Level {}** with **{} XP**. Need **{} XP** to reach Level {}.",
            user_id,
            level,
            user_data.xp,
            xp_to_next,
            level + 1
        ),
    ).await;
}

pub async fn execute_xpleaderboard(ctx: &Context, msg: &Message, _args: &[&str]) {
    let Some(_guild_id) = msg.guild_id else {
        let _ = msg.reply(&ctx.http, "This command can only be used in a server.").await;
        return;
    };

    // This is a simplified version - in a real implementation, you'd want to scan all user files
    // For now, we'll just show a placeholder message
    let _ = msg.channel_id.say(
        &ctx.http,
        "🏆 **XP Leaderboard**\n\nNote: This feature requires scanning all user data files. A more efficient implementation would use a database.",
    ).await;
}
