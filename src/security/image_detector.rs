use image::DynamicImage;
use std::collections::HashSet;

pub struct ImageDetector {
    pub reference_hashes: HashSet<u64>,
}

impl ImageDetector {
    pub fn new() -> Self {
        Self {
            reference_hashes: HashSet::new(),
        }
    }

    pub fn compute_hash(&self, image: &DynamicImage) -> u64 {
        let resized = image.resize_exact(8, 8, image::imageops::FilterType::Triangle);
        let grayscale = resized.to_luma8();

        let mut hash: u64 = 0;
        let pixels: Vec<u8> = grayscale.pixels().map(|p| p[0]).collect();

        let avg = pixels.iter().map(|&p| p as u32).sum::<u32>() / pixels.len() as u32;

        for (i, &pixel) in pixels.iter().enumerate() {
            if pixel as u32 >= avg {
                hash |= 1u64 << i;
            }
        }

        hash
    }

    pub fn is_match(&self, image: &DynamicImage, threshold: u32) -> bool {
        let hash = self.compute_hash(image);

        for &ref_hash in &self.reference_hashes {
            let distance = self.hamming_distance(hash, ref_hash);
            if distance <= threshold {
                return true;
            }
        }

        false
    }

    fn hamming_distance(&self, hash1: u64, hash2: u64) -> u32 {
        (hash1 ^ hash2).count_ones()
    }

    pub fn add_reference(&mut self, hash: u64) {
        self.reference_hashes.insert(hash);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resized_portrait_and_landscape_keep_the_same_hash() {
        let detector = ImageDetector::new();
        for (width, height) in [(80, 20), (20, 80)] {
            let img = DynamicImage::ImageLuma8(image::GrayImage::from_fn(width, height, |x, _| {
                image::Luma([if x < width / 2 { 0 } else { 255 }])
            }));
            let scaled =
                img.resize_exact(width * 2, height * 2, image::imageops::FilterType::Nearest);
            assert_eq!(detector.compute_hash(&img), detector.compute_hash(&scaled));
            assert_eq!(detector.compute_hash(&img).count_ones(), 32);
        }
    }
}
