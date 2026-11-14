pub mod automod;
pub mod commands;
pub mod handler;
pub mod image_detector;
pub mod image_loader;
pub mod settings;

use image_detector::ImageDetector;
use serenity::prelude::TypeMapKey;
use std::{path::PathBuf, sync::Arc};

pub struct SecurityManager {
    pub image_detector: Arc<tokio::sync::Mutex<ImageDetector>>,
    pub http: reqwest::Client,
    pub spam_tracker: tokio::sync::Mutex<automod::SpamTracker>,
    pub raid_tracker: tokio::sync::Mutex<automod::RaidTracker>,
}

impl TypeMapKey for SecurityManager {
    type Value = Arc<SecurityManager>;
}

impl SecurityManager {
    pub fn new() -> Self {
        Self {
            spam_tracker: Default::default(),
            raid_tracker: Default::default(),
            image_detector: Arc::new(tokio::sync::Mutex::new(ImageDetector::new())),
            http: reqwest::Client::builder()
                .timeout(std::time::Duration::from_secs(15))
                .build()
                .expect("Failed to build image download client"),
        }
    }

    pub fn images_directory(&self) -> PathBuf {
        find_images_directory(
            &std::env::current_dir().unwrap_or_else(|_| PathBuf::from(".")),
            std::env::current_exe().ok().as_deref(),
            std::env::var_os("SCAM_IMAGES_DIR")
                .filter(|p| !p.is_empty())
                .map(PathBuf::from)
                .as_deref(),
        )
    }

    // Called before the runtime starts, or from spawn_blocking when reloading.
    pub fn load_reference_images(&self) -> anyhow::Result<image_loader::LoadReport> {
        let directory = self.images_directory();
        let mut replacement = ImageDetector::new();
        let report = image_loader::load_reference_images(&mut replacement, &directory)?;
        *self.image_detector.blocking_lock() = replacement;
        println!(
            "Scam images: loaded {}, failed {}, skipped {} non-image files from {}",
            report.loaded,
            report.failed,
            report.skipped,
            report.directory.display()
        );
        if report.loaded == 0 {
            eprintln!("Image protection has no reference images. Set SCAM_IMAGES_DIR and use !security reloadimages.");
        }
        Ok(report)
    }

    pub fn load_settings(&self, guild_id: u64) -> anyhow::Result<settings::SecuritySettings> {
        Ok(crate::storage::load_json(guild_id, "security.json")?.unwrap_or_default())
    }

    pub fn save_settings(
        &self,
        guild_id: u64,
        settings: &settings::SecuritySettings,
    ) -> anyhow::Result<()> {
        crate::storage::save_json(guild_id, "security.json", settings)
    }
}

// Cargo places binaries in target/debug or target/release. Also search their
// parents so running the binary from a different working directory still works.
fn find_images_directory(
    cwd: &std::path::Path,
    executable: Option<&std::path::Path>,
    explicit: Option<&std::path::Path>,
) -> PathBuf {
    if let Some(path) = explicit {
        return if path.is_absolute() {
            path.to_path_buf()
        } else {
            cwd.join(path)
        };
    }
    let candidates: Vec<_> = std::iter::once(cwd.to_path_buf())
        .chain(
            executable
                .into_iter()
                .filter_map(|p| p.parent())
                .flat_map(|p| p.ancestors().take(4).map(|p| p.to_path_buf())),
        )
        .collect();
    for base in &candidates {
        let path = base.join("scam_images");
        if path.is_dir() {
            return path;
        }
    }
    // Older deployments keep their references in target/debug even when the
    // running binary has moved to target/release or the project directory.
    for base in &candidates {
        for relative in ["target/debug/scam_images", "target/release/scam_images"] {
            let path = base.join(relative);
            if path.is_dir() {
                return path;
            }
        }
    }
    cwd.join("scam_images")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn release_binary_finds_images_in_debug_directory() {
        let root =
            std::env::temp_dir().join(format!("novabot-debug-images-{}", uuid::Uuid::new_v4()));
        let images = root.join("target/debug/scam_images");
        std::fs::create_dir_all(&images).unwrap();
        let executable = root.join("target/release/discord-bot");
        assert_eq!(
            find_images_directory(&root, Some(&executable), None),
            images
        );
        assert_eq!(
            find_images_directory(&root.join("elsewhere"), Some(&executable), None),
            images
        );
        let configured = root.join("configured-images");
        assert_eq!(
            find_images_directory(&root, Some(&executable), Some(&configured)),
            configured
        );
        std::fs::create_dir_all(root.join("scam_images")).unwrap();
        assert_eq!(
            find_images_directory(&root, Some(&executable), None),
            root.join("scam_images")
        );
        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn finds_project_images_when_launched_outside_project() {
        let root = std::env::temp_dir().join(format!("novabot-paths-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(root.join("scam_images")).unwrap();
        let executable = root.join("target/release/discord-bot");
        assert_eq!(
            find_images_directory(&root.join("elsewhere"), Some(&executable), None),
            root.join("scam_images")
        );
        assert_eq!(
            find_images_directory(
                &root,
                Some(&executable),
                Some(std::path::Path::new("custom"))
            ),
            root.join("custom")
        );
        std::fs::remove_dir_all(root).unwrap();
    }
}
