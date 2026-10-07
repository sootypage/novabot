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

    if manager.get(guild_id).is_some() {
        match manager.remove(guild_id).await {
            Ok(_) => {
                say(ctx, msg, "👋 Left the voice channel.")
                    .await;
            }

            Err(error) => {
                eprintln!("Error leaving voice: {:?}", error);

                say(
                    ctx,
                    msg,
                    "❌ Failed to leave the voice channel.",
                )
                .await;
            }
        }
    } else {
        say(
            ctx,
            msg,
            "❌ I'm not in a voice channel.",
        )
        .await;
    }
}