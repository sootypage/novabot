use std::{
    collections::HashMap,
    sync::{Arc, Mutex, OnceLock, RwLock},
    time::Duration,
};

use reqwest::Client;
use serenity::model::id::GuildId;
use songbird::{input::YoutubeDl, tracks::Track, Songbird};

use super::{fetch_playlist, TrackErrorNotifier};

const TICK: Duration = Duration::from_secs(2);

type RadioTracks = Arc<Vec<(String, String)>>;

static TRACKS: OnceLock<RwLock<Option<RadioTracks>>> = OnceLock::new();
static INDICES: OnceLock<Mutex<HashMap<GuildId, usize>>> = OnceLock::new();
static PLAYLIST_URL: OnceLock<String> = OnceLock::new();
static FETCH_LOCK: OnceLock<tokio::sync::Mutex<()>> = OnceLock::new();

fn tracks_cache() -> &'static RwLock<Option<RadioTracks>> {
    TRACKS.get_or_init(|| RwLock::new(None))
}

fn indices() -> &'static Mutex<HashMap<GuildId, usize>> {
    INDICES.get_or_init(|| Mutex::new(HashMap::new()))
}

async fn playlist() -> Option<RadioTracks> {
    if let Ok(cache) = tracks_cache().read() {
        if let Some(tracks) = cache.as_ref() {
            return Some(tracks.clone());
        }
    }

    // Only one guild fetches the playlist at a time; the rest reuse the cache.
    let _guard = FETCH_LOCK
        .get_or_init(|| tokio::sync::Mutex::new(()))
        .lock()
        .await;

    if let Ok(cache) = tracks_cache().read() {
        if let Some(tracks) = cache.as_ref() {
            return Some(tracks.clone());
        }
    }

    let url = PLAYLIST_URL.get()?.clone();

    match fetch_playlist(&url).await {
        Ok(tracks) if !tracks.is_empty() => {
            let tracks: RadioTracks = Arc::new(tracks);
            if let Ok(mut cache) = tracks_cache().write() {
                *cache = Some(tracks.clone());
            }
            println!(
                "[Radio] Loaded {} tracks from the radio playlist",
                tracks.len()
            );
            Some(tracks)
        }
        Ok(_) => None,
        Err(error) => {
            eprintln!("[Radio] Could not load the radio playlist: {error}");
            None
        }
    }
}

fn next_index(guild_id: GuildId, len: usize) -> usize {
    let mut indices = match indices().lock() {
        Ok(indices) => indices,
        Err(_) => return 0,
    };

    // Random starting position so servers don't all play the same song.
    let index = indices
        .entry(guild_id)
        .or_insert_with(|| fastrand::usize(..len.max(1)));
    let current = *index;
    *index = (*index + 1) % len.max(1);
    current
}

/// Keeps voice channels playing the configured radio playlist whenever
/// their queue runs dry. Spawned once at startup when
/// `RADIO_PLAYLIST_URL` is set.
pub async fn run(manager: Arc<Songbird>, playlist_url: String) {
    if PLAYLIST_URL.set(playlist_url).is_err() {
        return;
    }

    let mut interval = tokio::time::interval(TICK);
    interval.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);

    loop {
        interval.tick().await;

        let Some(tracks) = playlist().await else {
            continue;
        };

        for (songbird_guild, call) in manager.iter() {
            let guild_id = GuildId::new(songbird_guild.0.get());
            let mut handler = call.lock().await;

            // Anything in the queue (including the current track) means
            // members are listening to their own music.
            if !handler.queue().is_empty() {
                continue;
            }

            let index = next_index(guild_id, tracks.len());
            let Some((title, url)) = tracks.get(index) else {
                continue;
            };

            let source = YoutubeDl::new(Client::new(), url.clone());
            let track = Track::new_with_data(
                source.into(),
                Arc::new(format!("📻 {title}")),
            );
            let track_handle = handler.enqueue(track).await;

            if let Err(error) = track_handle.add_event(
                songbird::events::Event::Track(songbird::events::TrackEvent::Error),
                TrackErrorNotifier,
            ) {
                eprintln!("[Radio] Could not attach track error listener: {:?}", error);
            }

            println!("[Radio] Now playing for guild {guild_id}: {title}");
        }
    }
}
