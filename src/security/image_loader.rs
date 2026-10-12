use crate::security::image_detector::ImageDetector;
use anyhow::Result;
use std::path::Path;

pub fn load_reference_images(detector: &mut ImageDetector, images_dir: &Path) -> Result<()> {
    if !images_dir.exists() {
        eprintln!("Reference images directory not found: {:?}", images_dir);
        return Ok(());
    }

    let entries = std::fs::read_dir(images_dir)?;

    for entry in entries {
        let entry = entry?;
        let path = entry.path();

        if path.extension().map_or(false, |ext| {
            matches!(ext.to_str(), Some("png") | Some("jpg") | Some("jpeg") | Some("webp"))
        }) {
            match image::open(&path) {
                Ok(img) => {
                    let hash = detector.compute_hash(&img);
                    detector.add_reference(hash);
                    println!("Loaded reference image: {:?} (hash: {:016x})", path, hash);
                }
                Err(e) => {
                    eprintln!("Failed to load image {:?}: {:?}", path, e);
                }
            }
        }
    }

    Ok(())
}
