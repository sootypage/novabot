use serenity::{
    builder::{CreateEmbed, CreateEmbedFooter, CreateMessage},
    model::channel::Message,
    prelude::*,
};

pub async fn execute(ctx: &Context, msg: &Message, args: &[&str]) {
    if let Some(topic) = args.first().and_then(|topic| crate::commands::community::help(&topic.to_lowercase())) {
        let _ = msg.channel_id.say(&ctx.http, topic).await;
        return;
    }

    let embed = CreateEmbed::new()
        .title("🤖 NovaBot")
        .description(
            "Your all-in-one community bot.\n\
             Prefixes: `!` `,` `.` `?` — use `!help <topic>` for details.",
        )
        .field(
            "🛡️ Moderation",
            "`ban` `kick` `unban` `warn` `warnings`\n\
             `timeout` `purge` `lockdown` `nick` `modnote`",
            true,
        )
        .field(
            "🤖 AI & Security",
            "Mention me or `!ai setup` for AI chat\n\
             `!automod` `!security` — anti-raid, spam,\n\
             scam detection & more",
            true,
        )
        .field(
            "🎵 Music",
            "`join` `leave` `play` `skip` `pause` `resume`\n\
             `stop` `queue` `nowplaying` `volume` `playlist`\n\
             📻 Radio plays automatically when idle",
            true,
        )
        .field(
            "🎉 Community",
            "`!giveaway start #channel 1h prize`\n\
             `!tempvoice setup #channel` — join-to-create VC\n\
             `!ticket` `!report` `!event` `!remindme`\n\
             `!reactionrole` `!rules` `!quarantine`",
            true,
        )
        .field(
            "� Economy & Levels",
            "`balance` `daily` `work` `pay` `gamble` `steal`\n\
             `deposit` `withdraw` `leaderboard` `shop`\n\
             `rank` `level` `xpleaderboard` `quest`",
            true,
        )
        .field(
            "🎲 Fun & Info",
            "`joke` `roll` `coinflip` `trivia` `hangman`\n\
             `connect4` `rps`\n\
             `help` `ping` `serverinfo` `userinfo` `botinfo`",
            true,
        )
        .color(0x5865F2)
        .footer(CreateEmbedFooter::new(
            "Topics: moderation · tickets · events · games · economy · staff · roles · voice · giveaways · automod",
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
