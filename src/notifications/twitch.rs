use crate::notifications::duplicate::DuplicateTracker;
use crate::notifications::settings::NotificationSettings;
use anyhow::Result;
use reqwest::Client;
use serde::Deserialize;
use serenity::http::Http;
use std::sync::Arc;
use std::time::Duration;

#[derive(Debug, Deserialize)]
struct TwitchStream {
    id: String,
    user_name: String,
    title: String,
    game_name: String,
    thumbnail_url: String,
}

#[derive(Debug, Deserialize)]
struct TwitchStreamsResponse {
    data: Vec<TwitchStream>,
}

pub async fn monitor_streams(
    http: Arc<Http>,
    tracker: std::sync::Arc<DuplicateTracker>,
    settings: std::sync::Arc<tokio::sync::RwLock<std::collections::HashMap<u64, NotificationSettings>>>,
) {
    let client = Client::new();
    let mut interval = tokio::time::interval(Duration::from_secs(60));

    loop {
        interval.tick().await;

        let settings_read = settings.read().await;
        let all_streamers: Vec<(u64, crate::notifications::settings::TwitchStreamer)> = settings_read
            .iter()
            .flat_map(|(guild_id, guild_settings)| {
                guild_settings
                    .twitch_streamers
                    .iter()
                    .filter(|(_, s)| s.enabled)
                    .map(|(_id, s)| (*guild_id, s.clone()))
                    .collect::<Vec<_>>()
            })
            .collect();
        drop(settings_read);

        for (_guild_id, streamer) in all_streamers {
            if let Err(e) = check_stream_status(&http, &client, &tracker, _guild_id, &streamer).await {
                eprintln!("Error checking Twitch stream for {}: {:?}", streamer.username, e);
            }
        }
    }
}

async fn check_stream_status(
    http: &Http,
    client: &Client,
    tracker: &DuplicateTracker,
    _guild_id: u64,
    streamer: &crate::notifications::settings::TwitchStreamer,
) -> Result<()> {
    let token = std::env::var("TWITCH_TOKEN").ok();
    let client_id = std::env::var("TWITCH_CLIENT_ID").ok();

    if token.is_none() || client_id.is_none() {
        return Ok(());
    }

    let url = format!(
        "https://api.twitch.tv/helix/streams?user_login={}",
        streamer.username
    );

    let response = client
        .get(&url)
        .header("Client-Id", client_id.unwrap())
        .header("Authorization", format!("Bearer {}", token.unwrap()))
        .send()
        .await?;

    if !response.status().is_success() {
        return Ok(());
    }

    let data: TwitchStreamsResponse = response.json().await?;

    if let Some(stream) = data.data.first() {
        if !tracker.is_duplicate_stream(&stream.id).await {
            send_stream_notification(http, streamer, stream).await?;
        }
    }

    Ok(())
}

async fn send_stream_notification(
    http: &Http,
    streamer: &crate::notifications::settings::TwitchStreamer,
    stream: &TwitchStream,
) -> Result<()> {
    let channel_id = serenity::model::id::ChannelId::new(streamer.discord_channel_id);

    let message = format!(
        "🔴 **{} is live!**\n\n🎮 **Game:** {}\n📝 **Title:** {}\n\n🔗 Watch at: https://twitch.tv/{}",
        stream.user_name, stream.game_name, stream.title, streamer.username
    );

    channel_id.say(http, message).await?;

    Ok(())
}
