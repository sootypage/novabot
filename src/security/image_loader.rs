use crate::security::image_detector::ImageDetector;
use anyhow::{Context, Result};
use std::path::{Path, PathBuf};

pub fn reference_directories() -> Vec<PathBuf> {
    if let Some(path) = std::env::var_os("SCAM_IMAGES_DIR").filter(|path| !path.is_empty()) {
        return vec![PathBuf::from(path)];
    }

    let mut dirs = Vec::new();
    if let Ok(cwd) = std::env::current_dir() {
        dirs.push(cwd.join("scam_images"));
    }
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            let path = dir.join("scam_images");
            if !dirs.contains(&path) {
                dirs.push(path);
            }
            if let Some(project) = dir.ancestors().find(|parent| {
                parent.join("Cargo.toml").is_file() && parent.join("src/main.rs").is_file()
            }) {
                let path = project.join("scam_images");
                if !dirs.contains(&path) {
                    dirs.push(path);
                }
            }
        }
    }
    dirs
}

pub fn load_reference_images(detector: &mut ImageDetector, images_dir: &Path) -> Result<usize> {
    let entries = std::fs::read_dir(images_dir)
        .with_context(|| format!("Unable to read image directory {}", images_dir.display()))?;
    let mut loaded = 0;

    for entry in entries {
        let entry = entry?;
        let path = entry.path();

        if path.is_file()
            && path
                .extension()
                .and_then(|ext| ext.to_str())
                .is_some_and(|ext| {
                    ["png", "jpg", "jpeg", "webp"]
                        .iter()
                        .any(|format| ext.eq_ignore_ascii_case(format))
                })
        {
            match image::ImageReader::open(&path)
                .and_then(|reader| reader.with_guessed_format())
                .map_err(image::ImageError::from)
                .and_then(|reader| reader.decode())
            {
                Ok(img) => {
                    let hash = detector.compute_hash(&img);
                    detector.add_reference(hash);
                    loaded += 1;
                }
                Err(e) => {
                    eprintln!("Failed to load image {:?}: {:?}", path, e);
                }
            }
        }
    }

    Ok(loaded)
}
