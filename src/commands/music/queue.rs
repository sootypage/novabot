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
            say(
                ctx,
                msg,
                "📋 Queue is empty (not in voice).",
            )
            .await;
            return;
        }
    };

    let handler = handler_lock.lock().await;

    let queue = handler.queue().current_queue();

    if queue.is_empty() {
        say(
            ctx,
            msg,
            "📋 Queue is empty. Use `play <song>` to add music!",
        )
        .await;
        return;
    }

    let mut description = String::new();

    for (index, track) in queue.iter().take(10).enumerate() {
        let title: String = track.data::<String>().as_ref().clone();

        description.push_str(
            &format!("{}. {}\n", index + 1, title),
        );
    }

    if queue.len() > 10 {
        description.push_str(
            &format!(
                "...and {} more",
                queue.len() - 10
            ),
        );
    }

    let embed = CreateEmbed::new()
        .title("📋 Current Queue")
        .description(description)
        .color(0x1DB954);

    if let Err(error) = msg
        .channel_id
        .send_message(
            &ctx.http,
            CreateMessage::new().add_embed(embed),
        )
        .await
    {
        eprintln!("Error sending queue message: {:?}", error);
    }
}