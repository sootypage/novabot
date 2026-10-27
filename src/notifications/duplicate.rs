use std::collections::HashSet;
use std::sync::Arc;

pub struct DuplicateTracker {
    seen_streams: Arc<tokio::sync::Mutex<HashSet<String>>>,
    seen_videos: Arc<tokio::sync::Mutex<HashSet<String>>>,
}

impl DuplicateTracker {
    pub fn new() -> Self {
        Self {
            seen_streams: Arc::new(tokio::sync::Mutex::new(HashSet::new())),
            seen_videos: Arc::new(tokio::sync::Mutex::new(HashSet::new())),
        }
    }

    pub async fn is_duplicate_stream(&self, stream_id: &str) -> bool {
        let mut seen = self.seen_streams.lock().await;
        !seen.insert(stream_id.to_string())
    }

    pub async fn is_duplicate_video(&self, video_id: &str) -> bool {
        let mut seen = self.seen_videos.lock().await;
        !seen.insert(video_id.to_string())
    }

    pub async fn cleanup_old_entries(&self) {
        let mut streams = self.seen_streams.lock().await;
        let mut videos = self.seen_videos.lock().await;

        streams.clear();
        videos.clear();
    }
}
