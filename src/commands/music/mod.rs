pub mod join;
pub mod leave;
pub mod play;
pub mod radio;
pub mod skip;
pub mod pause;
pub mod resume;
pub mod stop;
pub mod queue;
pub mod nowplaying;
pub mod volume;
pub mod playlist;

use std::process::Command;

use serenity::{
    client::Context,
    model::{
        channel::Message,
        id::ChannelId,
    },
};

use songbird::{
    events::{Event, EventContext, EventHandler as VoiceEventHandler},
};

/// Gets the voice channel that the user is currently connected to.
pub async fn user_voice_channel(
    ctx: &Context,
    msg: &Message,
) -> Option<ChannelId> {
    let guild_id = msg.guild_id?;

    let guild = ctx.cache.guild(guild_id)?;

    guild
        .voice_states
        .get(&msg.author.id)
        .and_then(|state| state.channel_id)
}

/// Sends a normal message to the command channel.
pub async fn say(
    ctx: &Context,
    msg: &Message,
    text: &str,
) {
    if let Err(error) = msg.channel_id.say(&ctx.http, text).await {
        eprintln!("Error sending message: {:?}", error);
    }
}

/// Fetches every playable entry of a YouTube playlist via yt-dlp.
///
/// Returns `(title, video_url)` pairs. Errors are user-facing strings;
/// details are logged to stderr.
pub(crate) async fn fetch_playlist(playlist_url: &str) -> Result<Vec<(String, String)>, String> {
    let url = playlist_url.to_string();

    let output = match tokio::task::spawn_blocking(move || {
        Command::new("yt-dlp")
            .args([
                "--flat-playlist",
                "--dump-single-json",
                "--no-warnings",
                "--ignore-errors",
                "--yes-playlist",
                &url,
            ])
            .output()
    })
    .await
    {
        Ok(Ok(output)) => output,
        Ok(Err(error)) => {
            eprintln!("[Music] Could not start yt-dlp: {:?}", error);
            return Err(
                "❌ Couldn't run yt-dlp. Make sure `yt-dlp.exe` is available on NovaBot's PATH."
                    .to_string(),
            );
        }
        Err(error) => {
            eprintln!("[Music] Playlist task failed: {:?}", error);
            return Err("❌ The playlist lookup failed.".to_string());
        }
    };

    if !output.status.success() {
        eprintln!(
            "[Music] yt-dlp playlist error: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        return Err(
            "❌ Couldn't read that playlist. Check that the playlist is public and that yt-dlp can access it."
                .to_string(),
        );
    }

    let data: serde_json::Value = match serde_json::from_slice(&output.stdout) {
        Ok(data) => data,
        Err(error) => {
            eprintln!("[Music] Could not parse playlist JSON: {:?}", error);
            return Err("❌ Couldn't read the playlist information.".to_string());
        }
    };

    let entries = match data["entries"].as_array() {
        Some(entries) => entries,
        None => return Err("❌ No songs were found in that playlist.".to_string()),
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

        // Prefer the entry's real page URL — YouTube Music playlists point
        // at music.youtube.com, and many of those tracks don't exist on
        // regular youtube.com watch URLs.
        let video_url = entry["webpage_url"]
            .as_str()
            .or_else(|| entry["url"].as_str())
            .filter(|url| url.starts_with("http"))
            .map(str::to_string)
            .unwrap_or_else(|| format!("https://www.youtube.com/watch?v={}", id));

        tracks.push((title, video_url));
    }

    if tracks.is_empty() {
        return Err("❌ No playable songs were found in that playlist.".to_string());
    }

    Ok(tracks)
}

/// Logs track playback errors to stderr.
pub(crate) struct TrackErrorNotifier;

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
