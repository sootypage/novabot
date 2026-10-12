pub mod commands;
pub mod handler;
pub mod image_detector;
pub mod image_loader;
pub mod settings;

use settings::SecuritySettings;
use image_detector::ImageDetector;
use std::sync::Arc;
use serenity::prelude::TypeMapKey;

#[derive(Clone)]
pub struct SecurityManager {
    pub settings: Arc<tokio::sync::RwLock<SecuritySettings>>,
    pub image_detector: Arc<tokio::sync::Mutex<ImageDetector>>,
}

impl TypeMapKey for SecurityManager {
    type Value = Arc<SecurityManager>;
}

impl SecurityManager {
    pub fn new() -> Self {
        let detector = ImageDetector::new();

        Self {
            settings: Arc::new(tokio::sync::RwLock::new(SecuritySettings::default())),
            image_detector: Arc::new(tokio::sync::Mutex::new(detector)),
        }
    }

    pub fn load_reference_images(&self) {
        let bot_dir = std::env::current_exe()
            .ok()
            .and_then(|p| p.parent().map(|p| p.to_path_buf()))
            .unwrap_or_else(|| std::path::PathBuf::from("."));

        let images_dir = bot_dir.join("scam_images");
        let mut detector = self.image_detector.blocking_lock();
        if let Err(e) = image_loader::load_reference_images(&mut detector, &images_dir) {
            eprintln!("Failed to load reference images: {:?}", e);
        }
    }

    pub async fn load_settings(&self, guild_id: u64) {
        if let Ok(Some(guild_settings)) = crate::storage::load_json::<SecuritySettings>(guild_id, "security.json") {
            let mut settings = self.settings.write().await;
            *settings = guild_settings;
        }
    }

    pub async fn save_settings(&self, guild_id: u64) -> Result<(), anyhow::Error> {
        let settings = self.settings.read().await;
        crate::storage::save_json(guild_id, "security.json", &*settings)?;
        Ok(())
    }
}
