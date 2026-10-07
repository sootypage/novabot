use serenity::{
    client::Context,
    model::channel::Message,
};

use super::say;

pub async fn execute(
    ctx: &Context,
    msg: &Message,
    _args: &[&str],
) {
    let guild_id = match msg.guild_id {
        Some(id) => id,
        None => {
            say(
                ctx,
                msg,
                "❌ This command can only be used in a server.",
            )
            .await;
            return;
        }
    };

    let manager = match songbird::get(ctx).await {
        Some(manager) => manager.clone(),
        None => {
            say(ctx, msg, "❌ Music system is not available.")
                .await;
            return;
        }
    };

    let handler_lock = match manager.get(guild_id) {
        Some(handler) => handler,
        None => {
            say(
                ctx,
                msg,
                "❌ I'm not in a voice channel.",
            )
            .await;
            return;
        }
    };

    let handler = handler_lock.lock().await;

    match handler.queue().current() {
        Some(track) => {
            if let Err(error) = track.play() {
                eprintln!("Resume error: {:?}", error);

                say(ctx, msg, "❌ Failed to resume the music.")
                    .await;
            } else {
                say(ctx, msg, "▶️ Resumed!").await;
            }
        }

        None => {
            say(ctx, msg, "❌ Nothing is paused.").await;
        }
    }
}