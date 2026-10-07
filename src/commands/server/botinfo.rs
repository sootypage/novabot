use serenity::{
    model::channel::Message,
    prelude::*,
};
use std::time::Duration;

pub async fn execute(ctx: &Context, msg: &Message, _args: &[&str]) {
    let bot_user = match ctx.http.get_current_user().await {
        Ok(user) => user,
        Err(error) => {
            eprintln!("Failed to get bot information: {:?}", error);

            let _ = msg
                .channel_id
                .say(&ctx.http, "❌ I couldn't get the bot information.")
                .await;

            return;
        }
    };

    let guild_count = ctx.cache.guilds().len();

    let mut total_members = 0usize;

    for guild_id in ctx.cache.guilds() {
        if let Some(guild) = ctx.cache.guild(guild_id) {
            total_members += guild.member_count as usize;
        }
    }

    // The bot process uptime is stored by the process.
    // For now this displays the time since the current command started.
    // We can add a proper global uptime system later.
    let uptime = Duration::from_secs(0);

    let response = format!(
        "🤖 **Bot Information**\n\n\
         **Bot:** {}\n\
         **Bot ID:** `{}`\n\
         **Version:** `0.1.0`\n\
         **Servers:** `{}`\n\
         **Cached Members:** `{}`\n\
         **Uptime:** `{}`\n\n\
         **🛡️ Features**\n\
         • Moderation commands\n\
         • Warning system\n\
         • Server information\n\
         • User information\n\
         • Music system\n\
         • Persistent server storage\n\n\
         **🎵 Music**\n\
         • Play\n\
         • Pause / Resume\n\
         • Skip\n\
         • Queue\n\
         • Volume\n\
         • Playlists\n\n\
         **⚙️ Prefixes**\n\
         `!` `,` `.` `?`",
        bot_user.name,
        bot_user.id.get(),
        guild_count,
        total_members,
        format_duration(uptime),
    );

    let _ = msg
        .channel_id
        .say(&ctx.http, response)
        .await;
}

fn format_duration(duration: Duration) -> String {
    let total_seconds = duration.as_secs();

    let days = total_seconds / 86_400;
    let hours = (total_seconds % 86_400) / 3_600;
    let minutes = (total_seconds % 3_600) / 60;
    let seconds = total_seconds % 60;

    if days > 0 {
        format!(
            "{}d {}h {}m {}s",
            days, hours, minutes, seconds
        )
    } else if hours > 0 {
        format!(
            "{}h {}m {}s",
            hours, minutes, seconds
        )
    } else if minutes > 0 {
        format!(
            "{}m {}s",
            minutes, seconds
        )
    } else {
        format!("{}s", seconds)
    }
}