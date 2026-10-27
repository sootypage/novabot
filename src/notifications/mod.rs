pub mod duplicate;
pub mod settings;
pub mod twitch;
pub mod youtube;

use duplicate::DuplicateTracker;
use settings::NotificationSettings;
use serenity::http::Http;
use std::sync::Arc;
use std::collections::HashMap;

#[derive(Clone)]
pub struct NotificationManager {
    pub settings: Arc<tokio::sync::RwLock<HashMap<u64, NotificationSettings>>>,
    pub duplicate_tracker: Arc<DuplicateTracker>,
}

impl NotificationManager {
    pub fn new() -> Self {
        Self {
            settings: Arc::new(tokio::sync::RwLock::new(HashMap::new())),
            duplicate_tracker: Arc::new(DuplicateTracker::new()),
        }
    }

    pub async fn load_settings(&self, guild_id: u64) {
        let mut settings = self.settings.write().await;
        if let Ok(Some(guild_settings)) = crate::storage::load_json::<NotificationSettings>(guild_id, "notifications.json") {
            settings.insert(guild_id, guild_settings);
        }
    }

    pub async fn start(&self, http: Arc<Http>) {
        let http_clone = http.clone();
        let tracker = self.duplicate_tracker.clone();
        let settings = self.settings.clone();

        tokio::spawn(async move {
            twitch::monitor_streams(http_clone, tracker, settings).await;
        });

        let http_clone = http.clone();
        let tracker = self.duplicate_tracker.clone();
        let settings = self.settings.clone();

        tokio::spawn(async move {
            youtube::monitor_videos(http_clone, tracker, settings).await;
        });
    }
}
