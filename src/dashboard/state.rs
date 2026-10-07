use reqwest::Client;
use serde::{Deserialize, Serialize};
use std::{
    collections::HashMap,
    sync::{Arc, RwLock},
};

#[derive(Clone)]
pub struct DashboardState {
    pub client: Client,
    pub client_id: String,
    pub client_secret: String,
    pub redirect_uri: String,
    pub bot_token: String,

    pub sessions: Arc<RwLock<HashMap<String, DashboardSession>>>,

    pub oauth_states: Arc<RwLock<HashMap<String, ()>>>,
}

#[derive(Clone)]
pub struct DashboardSession {
    pub user: DiscordUser,
    pub guilds: Vec<DiscordGuild>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DiscordUser {
    pub id: String,

    pub username: String,

    #[serde(default)]
    pub global_name: Option<String>,

    #[serde(default)]
    pub avatar: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DiscordGuild {
    pub id: String,

    pub name: String,

    #[serde(default)]
    pub icon: Option<String>,

    #[serde(default)]
    pub owner: bool,

    #[serde(default)]
    pub permissions: Option<String>,

    #[serde(default)]
    pub approximate_member_count: Option<u64>,

    #[serde(default)]
    pub approximate_presence_count: Option<u64>,
}

impl DiscordGuild {
    pub fn is_admin(&self) -> bool {
        if self.owner {
            return true;
        }

        match &self.permissions {
            Some(permissions) => match permissions.parse::<u64>() {
                Ok(value) => value & 0x8 != 0,
                Err(_) => false,
            },

            None => false,
        }
    }

    pub fn can_manage(&self) -> bool {
        self.owner || self.is_admin()
    }
}