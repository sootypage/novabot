use serenity::{
    client::Context,
    model::channel::Message,
};

use super::{say, user_voice_channel};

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

    let voice_channel = match user_voice_channel(ctx, msg).await {
        Some(channel) => channel,
        None => {
            say(
                ctx,
                msg,
                "❌ Join a voice channel first, then use `join`.",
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

    match manager.join(guild_id, voice_channel).await {
        Ok(_) => {
            say(
                ctx,
                msg,
                &format!("🔊 Joined <#{}>!", voice_channel),
            )
            .await;
        }

        Err(error) => {
            eprintln!("Error joining voice channel: {:?}", error);

            say(
                ctx,
                msg,
                "❌ Failed to join your voice channel. Check my voice permissions.",
            )
            .await;
        }
    }
}