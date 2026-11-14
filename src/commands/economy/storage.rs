use serde::{Deserialize, Serialize};
use std::collections::HashMap;

// Legacy JSON shapes, retained only for non-destructive migration.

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
}
