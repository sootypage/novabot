use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NotificationSettings {
    pub twitch_streamers: HashMap<String, TwitchStreamer>,
    pub youtube_creators: HashMap<String, YouTubeCreator>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TwitchStreamer {
    pub username: String,
    pub discord_channel_id: u64,
    pub enabled: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct YouTubeCreator {
    pub channel_id: String,
    pub discord_channel_id: u64,
    pub notify_livestreams: bool,
    pub notify_uploads: bool,
    pub enabled: bool,
}

impl Default for NotificationSettings {
    fn default() -> Self {
        Self {
            twitch_streamers: HashMap::new(),
            youtube_creators: HashMap::new(),
        }
    }
}
