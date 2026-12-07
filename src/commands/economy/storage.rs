use serde::{Deserialize, Serialize};
use std::collections::HashMap;

use crate::storage;

pub static TRANSACTIONS: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct EconomyData {
    #[serde(default)]
    pub wallets: HashMap<String, i64>,

    #[serde(default)]
    pub banks: HashMap<String, i64>,

    #[serde(default)]
    pub daily_claims: HashMap<String, i64>,

    #[serde(default)]
    pub work_claims: HashMap<String, i64>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct UserData {
    #[serde(default)]
    pub wallet: u64,

    #[serde(default)]
    pub bank: u64,

    #[serde(default)]
    pub last_daily: Option<i64>,

    #[serde(default)]
    pub last_work: Option<i64>,

    #[serde(default)]
    pub last_stolen: Option<i64>,

    #[serde(default)]
    pub inventory: HashMap<String, u64>,
    #[serde(default)]
    pub badge: Option<String>,
    #[serde(default)]
    pub daily_streak: u64,
    #[serde(default)]
    pub best_daily_streak: u64,
    #[serde(default)]
    pub last_quest: Option<i64>,
}

const FILE_NAME: &str = "economy.json";

pub fn load(guild_id: u64) -> EconomyData {
    match storage::load_json(guild_id, FILE_NAME) {
        Ok(Some(data)) => data,
        Ok(None) => EconomyData::default(),
        Err(error) => {
            eprintln!("Failed to load economy data: {error:?}");
            EconomyData::default()
        }
    }
}

pub fn save(guild_id: u64, data: &EconomyData) -> Result<(), String> {
    storage::save_json(guild_id, FILE_NAME, data)
        .map_err(|error| format!("{error:?}"))
}

pub fn wallet(data: &EconomyData, user_id: u64) -> i64 {
    *data.wallets.get(&user_id.to_string()).unwrap_or(&0)
}

pub fn bank(data: &EconomyData, user_id: u64) -> i64 {
    *data.banks.get(&user_id.to_string()).unwrap_or(&0)
}

pub fn set_wallet(data: &mut EconomyData, user_id: u64, amount: i64) {
    data.wallets.insert(user_id.to_string(), amount);
}

pub fn set_bank(data: &mut EconomyData, user_id: u64, amount: i64) {
    data.banks.insert(user_id.to_string(), amount);
}

// New per-user storage functions
pub fn load_user(user_id: u64) -> UserData {
    match load_user_checked(user_id) {
        Ok(data) => data,
        Err(error) => {
            eprintln!("Failed to load user economy data: {error:?}");
            UserData::default()
        }
    }
}

pub fn load_user_checked(user_id: u64) -> anyhow::Result<UserData> {
    Ok(storage::load_json(user_id, "user_economy.json")?.unwrap_or_default())
}

pub fn save_user_checked(user_id: u64, data: &UserData) -> anyhow::Result<()> {
    storage::save_json(user_id, "user_economy.json", data)
}

pub fn save_user(user_id: u64, data: &UserData) {
    if let Err(error) = save_user_checked(user_id, data) {
        eprintln!("Failed to save user economy data: {error:?}");
    }
}
