use std::sync::Arc;

use reqwest::Client;

use serenity::{
    client::Context,
    model::channel::Message,
};

use songbird::{
    input::YoutubeDl,
    tracks::Track,
};

use super::{say, user_voice_channel};

pub async fn execute(
    ctx: &Context,
    msg: &Message,
    args: &[&str],
) {
    if args.is_empty() {
        say(
            ctx,
            msg,
            "❌ Usage: `playlist <youtube_playlist_url>`",
        )
        .await;
        return;
    }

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

    let url = args[0].to_string();

    let manager = match songbird::get(ctx).await {
        Some(manager) => manager.clone(),
        None => {
            say(
                ctx,
                msg,
                "❌ Music system is not available.",
            )
            .await;
            return;
        }
    };

    // Automatically join the user's voice channel.
    if manager.get(guild_id).is_none() {
        let voice_channel = match user_voice_channel(ctx, msg).await {
            Some(channel) => channel,
            None => {
                say(
                    ctx,
                    msg,
                    "❌ Join a voice channel first.",
                )
                .await;
                return;
            }
        };

        if let Err(error) =
            manager.join(guild_id, voice_channel).await
        {
            eprintln!(
                "Auto-join failed: {:?}",
                error
            );

            say(
                ctx,
                msg,
                "❌ I couldn't join your voice channel.",
            )
            .await;

            return;
        }
    }

    let handler_lock = match manager.get(guild_id) {
        Some(handler) => handler,
        None => {
            say(
                ctx,
                msg,
                "❌ I'm not connected to a voice channel.",
            )
            .await;
            return;
        }
    };

    let mut handler = handler_lock.lock().await;

    // Songbird 0.6 requires a reqwest Client.
    let http_client = Client::new();

    let source = YoutubeDl::new(
        http_client,
        url.clone(),
    );

    handler
        .enqueue(
            Track::new_with_data(
                source.into(),
                Arc::new(url),
            ),
        )
        .await;

    say(
        ctx,
        msg,
        "🎵 Playlist queued! Use `queue` to view it.",
    )
    .await;
}