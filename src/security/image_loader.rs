use crate::security::image_detector::ImageDetector;
use anyhow::{Context, Result};
use std::path::{Path, PathBuf};

#[derive(Debug)]
pub struct LoadReport {
    pub loaded: usize,
    pub failed: usize,
    pub skipped: usize,
    pub errors: Vec<String>,
    pub directory: PathBuf,
}

pub fn supported_image(filename: &str) -> bool {
    Path::new(filename)
        .extension()
        .and_then(|e| e.to_str())
        .is_some_and(|e| {
            image::ImageFormat::from_extension(e.to_ascii_lowercase()).is_some()
                || e.eq_ignore_ascii_case("jfif")
        })
}

pub fn decode_image(bytes: &[u8]) -> Result<image::DynamicImage> {
    let mut reader = image::ImageReader::new(std::io::Cursor::new(bytes)).with_guessed_format()?;
    let mut limits = image::Limits::default();
    limits.max_image_width = Some(8192);
    limits.max_image_height = Some(8192);
    limits.max_alloc = Some(128 * 1024 * 1024);
    reader.limits(limits);
    Ok(reader.decode()?)
}

pub fn load_reference_images(
    detector: &mut ImageDetector,
    images_dir: &Path,
) -> Result<LoadReport> {
    let images_dir = images_dir.canonicalize().with_context(|| {
        format!(
            "Scam image folder does not exist or is inaccessible: {}",
            images_dir.display()
        )
    })?;
    let mut report = LoadReport {
        loaded: 0,
        failed: 0,
        skipped: 0,
        errors: Vec::new(),
        directory: images_dir.to_path_buf(),
    };
    let mut directories = vec![images_dir.to_path_buf()];
    while let Some(directory) = directories.pop() {
        for entry in std::fs::read_dir(&directory)
            .with_context(|| format!("Cannot read scam image directory {}", directory.display()))?
        {
            let entry = entry?;
            let path = entry.path();
            let kind = entry.file_type()?;
            if kind.is_dir() {
                directories.push(path);
            } else if kind.is_file() {
                let expected_image = supported_image(&path.to_string_lossy());
                // Downloaded pictures can have missing or incorrect extensions.
                // Inspect their signature instead of silently skipping real images.
                let result = (|| -> Result<Option<_>> {
                    anyhow::ensure!(
                        entry.metadata()?.len() <= 10 * 1024 * 1024,
                        "Image exceeds 10 MiB"
                    );
                    let bytes = std::fs::read(&path)?;
                    if !expected_image && image::guess_format(&bytes).is_err() {
                        return Ok(None);
                    }
                    Ok(Some(decode_image(&bytes)?))
                })();
                match result {
                    Ok(Some(img)) => {
                        detector.add_reference(detector.compute_hash(&img));
                        report.loaded += 1;
                    }
                    Ok(None) => report.skipped += 1,
                    Err(e) => {
                        report.failed += 1;
                        let error = format!("{}: {:#}", path.display(), e);
                        eprintln!("Cannot load scam image {}", error);
                        if report.errors.len() < 3 {
                            report.errors.push(error);
                        }
                    }
                }
            }
        }
    }
    Ok(report)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_uppercase_extensions() {
        assert!(supported_image("SCAM.PNG"));
        assert!(supported_image("scam.JpEg"));
        assert!(supported_image("scam.gif"));
        assert!(supported_image("scam.jfif"));
        assert!(supported_image("scam.avif"));
        assert!(supported_image("scam.tiff"));
        assert!(!supported_image("scam.txt"));
    }

    #[test]
    fn reload_reads_nested_images_and_reports_corrupt_files() {
        let root = std::env::temp_dir().join(format!("novabot-images-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(root.join("nested")).unwrap();
        image::GrayImage::new(20, 10)
            .save(root.join("nested/SCAM.PNG"))
            .unwrap();
        std::fs::copy(
            root.join("nested/SCAM.PNG"),
            root.join("download_without_extension"),
        )
        .unwrap();
        std::fs::write(root.join("notes.txt"), b"not a picture").unwrap();
        std::fs::write(root.join("bad.jpg"), b"broken").unwrap();
        let report = load_reference_images(&mut ImageDetector::new(), &root).unwrap();
        assert_eq!(report.loaded, 2);
        assert_eq!(report.failed, 1);
        assert_eq!(report.skipped, 1);
        assert_eq!(report.errors.len(), 1);
        assert!(report.errors[0].contains("bad.jpg"));
        std::fs::remove_dir_all(root).unwrap();
    }
}
