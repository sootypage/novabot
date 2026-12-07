use serenity::{model::channel::Message, prelude::Context};

pub async fn roll(ctx: &Context, msg: &Message, args: &[&str]) {
    let sides = match args {
        [] => Some(6),
        [sides] => sides
            .parse::<u32>()
            .ok()
            .filter(|sides| (2..=100).contains(sides)),
        _ => None,
    };

    let response = match sides {
        Some(sides) => {
            let result = fastrand::u32(1..=sides);
            format!("🎲 You rolled **{result}** on a {sides}-sided die.")
        }
        None => "Usage: `!roll [sides]` with a whole number from 2 to 100.".into(),
    };

    if let Err(error) = msg.channel_id.say(&ctx.http, response).await {
        eprintln!("[Roll] Failed to send result: {error}");
    }
}

pub async fn coinflip(ctx: &Context, msg: &Message) {
    let result = if fastrand::bool() { "Heads" } else { "Tails" };

    if let Err(error) = msg
        .channel_id
        .say(&ctx.http, format!("🪙 **{result}!**"))
        .await
    {
        eprintln!("[Coinflip] Failed to send result: {error}");
    }
}
