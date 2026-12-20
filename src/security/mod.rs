pub mod automod;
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
    pub image_detector: Arc<tokio::sync::Mutex<ImageDetector>>,
}

impl TypeMapKey for SecurityManager {
    type Value = Arc<SecurityManager>;
}

impl SecurityManager {
    pub fn new() -> Self {
        let detector = ImageDetector::new();

        Self {
            image_detector: Arc::new(tokio::sync::Mutex::new(detector)),
        }
    }

    pub fn load_reference_images(&self) -> anyhow::Result<usize> {
        let directories = image_loader::reference_directories();
        let mut detector = ImageDetector::new();
        let mut opened_directory = false;
        for directory in &directories {
            if directory.is_dir() {
                let loaded = image_loader::load_reference_images(&mut detector, directory)?;
                println!("Loaded {loaded} scam reference image(s) from {}", directory.display());
                opened_directory = true;
            }
        }
        anyhow::ensure!(opened_directory, "No scam image directory found in {directories:?}");
        let count = detector.reference_hashes.len();
        *self.image_detector.blocking_lock() = detector;
        if count == 0 {
            eprintln!("No usable scam reference images found in {directories:?}");
        }
        Ok(count)
    }
}

pub fn load_settings(guild_id: u64) -> anyhow::Result<SecuritySettings> {
    Ok(crate::storage::load_json(guild_id, "security.json")?.unwrap_or_default())
}
