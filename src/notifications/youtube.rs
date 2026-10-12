use crate::notifications::duplicate::DuplicateTracker;
use crate::notifications::settings::NotificationSettings;
use anyhow::Result;
use reqwest::Client;
use serde::Deserialize;
use serenity::http::Http;
use std::sync::Arc;
use std::time::Duration;

#[derive(Debug, Deserialize)]
struct YouTubeVideo {
    #[serde(rename = "videoId")]
    video_id: String,
    #[serde(rename = "snippet")]
    snippet: VideoSnippet,
}

#[derive(Debug, Deserialize)]
struct VideoSnippet {
    title: String,
    #[serde(rename = "channelId")]
    channel_id: String,
    #[serde(rename = "channelTitle")]
    channel_title: String,
    #[serde(rename = "publishedAt")]
    published_at: String,
    #[serde(rename = "liveBroadcastContent")]
    live_broadcast_content: String,
}

#[derive(Debug, Deserialize)]
struct YouTubeSearchResponse {
    items: Vec<YouTubeVideo>,
}

pub async fn monitor_videos(
    http: Arc<Http>,
    tracker: std::sync::Arc<DuplicateTracker>,
    settings: std::sync::Arc<tokio::sync::RwLock<std::collections::HashMap<u64, NotificationSettings>>>,
) {
    let client = Client::new();
    let mut interval = tokio::time::interval(Duration::from_secs(120));

    loop {
        interval.tick().await;

        let settings_read = settings.read().await;
        let all_creators: Vec<(u64, crate::notifications::settings::YouTubeCreator)> = settings_read
            .iter()
            .flat_map(|(guild_id, guild_settings)| {
                guild_settings
                    .youtube_creators
                    .iter()
                    .filter(|(_, c)| c.enabled)
                    .map(|(_id, c)| (*guild_id, c.clone()))
                    .collect::<Vec<_>>()
            })
            .collect();
        drop(settings_read);

        for (_guild_id, creator) in all_creators {
            if let Err(e) = check_channel_videos(&http, &client, &tracker, _guild_id, &creator).await {
                eprintln!(
                    "Error checking YouTube videos for {}: {:?}",
                    creator.channel_id, e
                );
            }
        }
    }
}

async fn check_channel_videos(
    http: &Http,
    client: &Client,
    tracker: &DuplicateTracker,
    _guild_id: u64,
    creator: &crate::notifications::settings::YouTubeCreator,
) -> Result<()> {
    let api_key = std::env::var("YOUTUBE_API_KEY").ok();

    if api_key.is_none() {
        return Ok(());
    }

    let url = format!(
        "https://www.googleapis.com/youtube/v3/search?part=snippet&channelId={}&order=date&type=video&maxResults=5&key={}",
        creator.channel_id,
        api_key.unwrap()
    );

    let response = client.get(&url).send().await?;

    if !response.status().is_success() {
        return Ok(());
    }

    let data: YouTubeSearchResponse = response.json().await?;

    for video in data.items {
        let is_live = video.snippet.live_broadcast_content == "live";

        if is_live && creator.notify_livestreams {
            if !tracker.is_duplicate_stream(&video.video_id).await {
                send_livestream_notification(http, creator, &video).await?;
            }
        } else if !is_live && creator.notify_uploads {
            if !tracker.is_duplicate_video(&video.video_id).await {
                send_upload_notification(http, creator, &video).await?;
            }
        }
    }

    Ok(())
}

async fn send_livestream_notification(
    http: &Http,
    creator: &crate::notifications::settings::YouTubeCreator,
    video: &YouTubeVideo,
) -> Result<()> {
    let channel_id = serenity::model::id::ChannelId::new(creator.discord_channel_id);

    let message = format!(
        "🔴 **{} is live on YouTube!**\n\n📝 **Title:** {}\n\n🔗 Watch at: https://www.youtube.com/watch?v={}",
        video.snippet.channel_title, video.snippet.title, video.video_id
    );

    channel_id.say(http, message).await?;

    Ok(())
}

async fn send_upload_notification(
    http: &Http,
    creator: &crate::notifications::settings::YouTubeCreator,
    video: &YouTubeVideo,
) -> Result<()> {
    let channel_id = serenity::model::id::ChannelId::new(creator.discord_channel_id);

    let message = format!(
        "🎬 **New video from {}!**\n\n📝 **Title:** {}\n\n🔗 Watch at: https://www.youtube.com/watch?v={}",
        video.snippet.channel_title, video.snippet.title, video.video_id
    );

    channel_id.say(http, message).await?;

    Ok(())
}
