use serenity::{
    model::channel::Message,
    prelude::*,
};

use std::time::Instant;

pub async fn execute(ctx: &Context, msg: &Message, _args: &[&str]) {
    let start = Instant::now();

    let mut message = match msg
        .channel_id
        .say(&ctx.http, "🏓 Pinging...")
        .await
    {
        Ok(message) => message,

        Err(error) => {
            eprintln!("Failed to send ping message: {:?}", error);
            return;
        }
    };

    let latency = start.elapsed().as_millis();

    let content = format!(
        "🏓 **Pong!**\n⏱️ Response time: **{} ms**",
        latency
    );

    if let Err(error) = message
        .edit(
            &ctx.http,
            serenity::builder::EditMessage::new().content(content),
        )
        .await
    {
        eprintln!("Failed to edit ping message: {:?}", error);
    }
}