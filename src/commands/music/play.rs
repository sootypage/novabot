use std::sync::Arc;

use reqwest::Client;

use serenity::{
    builder::{CreateEmbed, CreateMessage},
    client::Context,
    model::channel::Message,
};

use songbird::{
    events::{Event, TrackEvent},
    input::YoutubeDl,
    tracks::Track,
};

use super::{fetch_playlist, say, user_voice_channel, TrackErrorNotifier};

pub async fn execute(ctx: &Context, msg: &Message, args: &[&str]) {
    if args.is_empty() {
        say(
            ctx,
            msg,
            "❌ Usage: `!play <YouTube URL, playlist URL, or song name>`",
        )
        .await;
        return;
    }

    let guild_id = match msg.guild_id {
        Some(id) => id,
        None => {
            say(ctx, msg, "❌ This command can only be used in a server.").await;
            return;
        }
    };

    let query = args.join(" ");
    let is_url = query.starts_with("http://") || query.starts_with("https://");

    // A URL containing list= is treated as a playlist.
    let is_playlist = is_url && query.contains("list=");

    let manager = match songbird::get(ctx).await {
        Some(manager) => manager.clone(),
        None => {
            say(ctx, msg, "❌ The music system is not available.").await;
            return;
        }
    };

    // Join the user's voice channel if we are not already connected.
    if manager.get(guild_id).is_none() {
        let voice_channel = match user_voice_channel(ctx, msg).await {
            Some(channel) => channel,
            None => {
                say(
                    ctx,
                    msg,
                    "❌ Join a voice channel first, then use `!play`.",
                )
                .await;
                return;
            }
        };

        if let Err(error) = manager.join(guild_id, voice_channel).await {
            eprintln!("[Music] Failed to join voice channel: {:?}", error);
            say(ctx, msg, "❌ I couldn't join your voice channel.").await;
            return;
        }
    }

    // Resolve playlist entries outside the voice-handler lock.
    let tracks_to_add: Vec<(String, String)> = if is_playlist {
        match fetch_playlist(&query).await {
            Ok(tracks) => {
                println!("[Music] Queued {} playlist tracks", tracks.len());
                tracks
            }
            Err(error) => {
                say(ctx, msg, &error).await;
                return;
            }
        }
    } else {
        // A normal search or single-video URL remains supported.
        vec![(query.clone(), query.clone())]
    };

    let handler_lock = match manager.get(guild_id) {
        Some(handler) => handler,
        None => {
            say(ctx, msg, "❌ I'm not connected to a voice channel.").await;
            return;
        }
    };

    let mut handler = handler_lock.lock().await;
    let http_client = Client::new();

    let starting_position = handler.queue().len() + 1;
    let total = tracks_to_add.len();

    for (index, (title, source_url)) in tracks_to_add.iter().enumerate() {
        let source = if is_url {
            YoutubeDl::new(http_client.clone(), source_url.clone())
        } else {
            YoutubeDl::new_search(http_client.clone(), source_url.clone())
        };

        let track = Track::new_with_data(source.into(), Arc::new(title.clone()));
        let track_handle = handler.enqueue(track).await;

        
if let Err(error) = track_handle
    .add_event(Event::Track(TrackEvent::Error), TrackErrorNotifier)
{
    eprintln!(
        "[Music] Could not attach track error listener: {:?}",
        error
    );
}


        println!(
            "[Music] Queued: {:?} (guild {}, playlist item {}/{})",
            title,
            guild_id,
            index + 1,
            total
        );
    }

    let end_position = starting_position + total.saturating_sub(1);
    drop(handler);

    let description = if is_playlist {
        format!(
            "Added **{} songs** to the queue.\nQueue positions: **#{}–#{}**",
            total, starting_position, end_position
        )
    } else {
        format!(
            "**{}**\nQueue position: **#{}**",
            tracks_to_add[0].0, starting_position
        )
    };

    let embed = CreateEmbed::new()
        .title(if is_playlist {
            "🎶 Playlist added to queue"
        } else {
            "🎵 Added to queue"
        })
        .description(description)
        .field("Requested by", msg.author.name.clone(), true)
        .color(0x1DB954);

    if let Err(error) = msg
        .channel_id
        .send_message(&ctx.http, CreateMessage::new().add_embed(embed))
        .await
    {
        eprintln!("[Music] Could not send queue confirmation: {:?}", error);
    }
}