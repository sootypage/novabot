use serenity::{
    client::Context,
    model::channel::Message,
};

use super::say;

pub async fn execute(
    ctx: &Context,
    msg: &Message,
    args: &[&str],
) {
    if args.is_empty() {
        say(
            ctx,
            msg,
            "❌ Usage: `volume <0-100>`",
        )
        .await;
        return;
    }

    let requested_volume = match args[0].parse::<f32>() {
        Ok(value) => value,
        Err(_) => {
            say(ctx, msg, "❌ Invalid volume.").await;
            return;
        }
    };

    let volume = (requested_volume / 100.0)
        .clamp(0.0, 1.0);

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

    if let Some(track) = handler.queue().current() {
        if let Err(error) = track.set_volume(volume) {
            eprintln!("Volume error: {:?}", error);

            say(
                ctx,
                msg,
                "❌ Failed to change the volume.",
            )
            .await;

            return;
        }
    } else {
        say(ctx, msg, "❌ Nothing is playing.").await;
        return;
    }

    say(
        ctx,
        msg,
        &format!(
            "🔊 Volume set to {}%",
            (volume * 100.0) as u8
        ),
    )
    .await;
}