use serenity::{
    builder::{CreateEmbed, CreateMessage},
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
            say(ctx, msg, "❌ Nothing is playing.").await;
            return;
        }
    };

    let handler = handler_lock.lock().await;

    match handler.queue().current() {
        Some(track) => {
            let title: String =
                track.data::<String>().as_ref().clone();

            let embed = CreateEmbed::new()
                .title("🎵 Now Playing")
                .description(title)
                .color(0x1DB954);

            if let Err(error) = msg
                .channel_id
                .send_message(
                    &ctx.http,
                    CreateMessage::new().add_embed(embed),
                )
                .await
            {
                eprintln!(
                    "Error sending now playing message: {:?}",
                    error
                );
            }
        }

        None => {
            say(ctx, msg, "❌ Nothing is playing.").await;
        }
    }
}