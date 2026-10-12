use serde::{Deserialize, Serialize};

use crate::storage;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct UserLevelData {
    #[serde(default)]
    pub xp: u64,

    #[serde(default)]
    pub level: u64,

    #[serde(default)]
    pub messages: u64,

    #[serde(default)]
    pub last_xp_gain: Option<i64>,
}

pub fn load_user(user_id: u64) -> UserLevelData {
    match storage::load_json(user_id, "leveling.json") {
        Ok(Some(data)) => data,
        Ok(None) => UserLevelData::default(),
        Err(error) => {
            eprintln!("Failed to load leveling data: {error:?}");
            UserLevelData::default()
        }
    }
}

pub fn save_user(user_id: u64, data: &UserLevelData) {
    if let Err(error) = storage::save_json(user_id, "leveling.json", data) {
        eprintln!("Failed to save leveling data: {error:?}");
    }
}

pub fn xp_for_level(level: u64) -> u64 {
    // XP formula: 100 * level^2
    100 * level * level
}

pub fn level_from_xp(xp: u64) -> u64 {
    // Reverse of xp_for_level: sqrt(xp / 100)
    (xp as f64 / 100.0).sqrt() as u64
}

pub fn xp_to_next_level(current_xp: u64) -> u64 {
    let current_level = level_from_xp(current_xp);
    let next_level = current_level + 1;
    xp_for_level(next_level) - current_xp
}
