use serenity::{
    builder::{CreateEmbed, CreateMessage},
    model::channel::Message,
    prelude::*,
};

pub async fn execute(ctx: &Context, msg: &Message, args: &[&str]) {
    if let Some(topic) = args.first().and_then(|topic| crate::commands::community::help(&topic.to_ascii_lowercase())) {
        let _ = msg.channel_id.say(&ctx.http, topic).await;
        return;
    }
    let embed = CreateEmbed::new()
        .title("📖 NovaBot Help Centre")
        .description(
            "Welcome to **NovaBot**! Here are the available commands.\n\
             Use any of the supported prefixes: `!` `,` `.` `?`",
        )
        .field(
            "🛡️ Moderation",
            "`ban <user_id> [reason]` — Ban a member\n\
             `kick <user_id>` — Kick a member\n\
             `unban <user_id>` — Unban a member\n\
             `warn <user_id> <reason>` — Warn a member\n\
             `warnings <user_id>` — View warnings",
            false,
        )
        .field(
            "🔒 Security",
            "`security setup #channel` — Set security log channel\n\
             `security antiraid on/off` — Toggle anti-raid\n\
             `security antispam on/off` — Toggle anti-spam\n\
             `security antinuke on/off` — Toggle anti-nuke\n\
             `security blocklink <url>` — Block a link\n\
             `security blockword <word>` — Block a word\n\
             `security exemptrole @role` — Exempt a role\n\
             `security exemptuser @user` — Exempt a user\n\
             `security scamdetection on/off` — Toggle scam detection\n\
             `security reloadimages` — Reload scam images",
            false,
        )
        .field(
            "⚙️ Server Configuration",
            "`settings` — View server settings\n\
             `verify` — Verify yourself",
            false,
        )
        .field(
            "🎵 Music",
            "`join` — Join your voice channel\n\
             `leave` — Leave the voice channel\n\
             `play <song>` — Play a song or playlist\n\
             `skip` — Skip the current song\n\
             `pause` — Pause playback\n\
             `resume` — Resume playback\n\
             `stop` — Stop playback\n\
             `queue` — View the music queue\n\
             `nowplaying` — Show the current song\n\
             `volume <1-100>` — Change volume\n\
             `playlist` — Manage playlists",
            false,
        )
        .field(
            "💰 Economy",
            "`balance [@user]` — Check wallet and bank balance\n\
             `pay @user <amount>` — Pay another member\n\
             `give @user <amount>` — Give coins to someone\n\
             `daily` — Claim your daily reward ($1000)\n\
             `work` — Earn money by working (50-200)\n\
             `deposit <amount|all>` — Deposit money\n\
             `withdraw <amount|all>` — Withdraw money\n\
             `gamble <amount>` — Gamble your coins (50% win)\n\
             `steal @user` — Try to steal from someone (30% success)\n\
             `leaderboard` — View the richest members",
            false,
        )
        .field(
            "📊 Leveling",
            "`rank [@user]` — Check your rank and XP\n\
             `level [@user]` — Check your level\n\
             `xpleaderboard` — View the highest levels",
            false,
        )
        .field(
            "ℹ️ Information",
            "`help` — Show this help menu\n\
             `ping` — Check bot response time\n\
             `serverinfo` — View server information\n\
             `userinfo [@user]` — View user information\n\
             `avatar [@user]` — View a Discord avatar\n\
             `botinfo` — View bot information",
            false,
        )
        .field(
            "🎲 Fun",
            "`roll [sides]` — Roll a die with 2 to 100 sides (default 6)\n\
             `coinflip` — Flip a coin",
            false,
        )
        .field(
            "More commands",
            "Use !help with moderation, tickets, roles, events, games, economy, or staff for the full command list.",
            false,
        )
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
        eprintln!("[Help] Failed to send help embed: {:?}", error);
    }
}
