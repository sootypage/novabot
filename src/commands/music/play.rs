use std::{process::Command, sync::Arc};

use reqwest::Client;
use serde_json::Value;

use serenity::{
    builder::{CreateEmbed, CreateMessage},
    client::Context,
    model::channel::Message,
};

use songbird::{
    events::{Event, EventContext, EventHandler as VoiceEventHandler, TrackEvent},
    input::YoutubeDl,
    tracks::Track,
};

use super::{say, user_voice_channel};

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
        let playlist_url = query.clone();

        let result = tokio::task::spawn_blocking(move || {
            Command::new("yt-dlp")
                .args([
                    "--flat-playlist",
                    "--dump-single-json",
                    "--no-warnings",
                    "--ignore-errors",
                    "--yes-playlist",
                    &playlist_url,
                ])
                .output()
        })
        .await;

        let output = match result {
            Ok(Ok(output)) => output,
            Ok(Err(error)) => {
                eprintln!("[Music] Could not start yt-dlp: {:?}", error);
                say(
                    ctx,
                    msg,
                    "❌ Couldn't run yt-dlp. Make sure `yt-dlp.exe` is available on NovaBot's PATH.",
                )
                .await;
                return;
            }
            Err(error) => {
                eprintln!("[Music] Playlist task failed: {:?}", error);
                say(ctx, msg, "❌ The playlist lookup failed.").await;
                return;
            }
        };

        if !output.status.success() {
            eprintln!(
                "[Music] yt-dlp playlist error: {}",
                String::from_utf8_lossy(&output.stderr)
            );
            say(
                ctx,
                msg,
                "❌ Couldn't read that playlist. Check that the playlist is public and that yt-dlp can access it.",
            )
            .await;
            return;
        }

        let data: Value = match serde_json::from_slice(&output.stdout) {
            Ok(data) => data,
            Err(error) => {
                eprintln!("[Music] Could not parse playlist JSON: {:?}", error);
                say(ctx, msg, "❌ Couldn't read the playlist information.").await;
                return;
            }
        };

        let playlist_title = data["title"]
            .as_str()
            .unwrap_or("YouTube Playlist")
            .to_string();

        let entries = match data["entries"].as_array() {
            Some(entries) => entries,
            None => {
                say(ctx, msg, "❌ No songs were found in that playlist.").await;
                return;
            }
        };

        let mut tracks = Vec::new();

        for entry in entries {
            // Unavailable/private entries may have no ID.
            let id = match entry["id"].as_str() {
                Some(id) if !id.is_empty() => id,
                _ => continue,
            };

            let title = entry["title"]
                .as_str()
                .unwrap_or("Unknown title")
                .to_string();

            // Use a direct video URL for each queued track so that each
            // playlist item is played individually.
            let video_url = format!("https://www.youtube.com/watch?v={}", id);

            tracks.push((title, video_url));
        }

        if tracks.is_empty() {
            say(ctx, msg, "❌ No playable songs were found in that playlist.").await;
            return;
        }

        println!(
            "[Music] Found {} songs in playlist: {}",
            tracks.len(),
            playlist_title
        );

        tracks
    } else {
        let title = if is_url {
            query.clone()
        } else {
            query.clone()
        };

        // A normal search or single-video URL remains supported.
        vec![(title, query.clone())]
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

struct TrackErrorNotifier;

#[serenity::async_trait]
impl VoiceEventHandler for TrackErrorNotifier {
    async fn act(&self, ctx: &EventContext<'_>) -> Option<Event> {
        if let EventContext::Track(tracks) = ctx {
            for (state, handle) in *tracks {
                eprintln!(
                    "[Music] Track playback error. Track ID: {}, state: {:?}",
                    handle.uuid(),
                    state.playing
                );
            }
        }

        None
    }
}