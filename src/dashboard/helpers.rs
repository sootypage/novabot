use axum::http::HeaderMap;

use serde::Deserialize;

use crate::dashboard::{
    state::{DashboardSession, DashboardState, DiscordGuild},
};

pub fn get_session_id(headers: &HeaderMap) -> Option<String> {
    let cookie = headers.get("cookie")?.to_str().ok()?;

    for part in cookie.split(';') {
        let part = part.trim();

        if let Some(value) = part.strip_prefix("dashboard_session=") {
            return Some(value.to_string());
        }
    }

    None
}

pub fn get_session(
    headers: &HeaderMap,
    state: &DashboardState,
) -> Option<DashboardSession> {
    let session_id = get_session_id(headers)?;

    let sessions = state.sessions.read().ok()?;

    sessions.get(&session_id).cloned()
}

pub fn get_user_guild<'a>(
    session: &'a DashboardSession,
    guild_id: &str,
) -> Option<&'a DiscordGuild> {
    session
        .guilds
        .iter()
        .find(|guild| guild.id == guild_id && guild.can_manage())
}

pub async fn bot_is_in_guild(
    state: &DashboardState,
    guild_id: &str,
) -> bool {
    let url = format!(
        "https://discord.com/api/v10/guilds/{}",
        guild_id
    );

    match state
        .client
        .get(url)
        .header(
            "Authorization",
            format!("Bot {}", state.bot_token),
        )
        .send()
        .await
    {
        Ok(response) => response.status().is_success(),

        Err(error) => {
            eprintln!(
                "Failed to check bot membership for guild {}: {:?}",
                guild_id,
                error
            );

            false
        }
    }
}

#[derive(Debug, Deserialize)]
struct BotGuildInfo {
    #[serde(default)]
    pub owner_id: Option<String>,
}

#[derive(Debug, Deserialize)]
struct DiscordApiUser {
    pub id: String,

    pub username: String,

    #[serde(default)]
    pub global_name: Option<String>,
}

pub async fn get_guild_owner(
    state: &DashboardState,
    guild_id: &str,
) -> Option<String> {
    let guild_url = format!(
        "https://discord.com/api/v10/guilds/{}",
        guild_id
    );

    let guild_response = match state
        .client
        .get(guild_url)
        .header(
            "Authorization",
            format!("Bot {}", state.bot_token),
        )
        .send()
        .await
    {
        Ok(response) => response,

        Err(error) => {
            eprintln!(
                "Failed to get guild owner for {}: {:?}",
                guild_id,
                error
            );

            return None;
        }
    };

    if !guild_response.status().is_success() {
        return None;
    }

    let guild_info = match guild_response.json::<BotGuildInfo>().await {
        Ok(info) => info,

        Err(error) => {
            eprintln!(
                "Failed to parse guild information for {}: {:?}",
                guild_id,
                error
            );

            return None;
        }
    };

    let owner_id = guild_info.owner_id?;

    let user_url = format!(
        "https://discord.com/api/v10/users/{}",
        owner_id
    );

    let user_response = match state
        .client
        .get(user_url)
        .header(
            "Authorization",
            format!("Bot {}", state.bot_token),
        )
        .send()
        .await
    {
        Ok(response) => response,

        Err(error) => {
            eprintln!(
                "Failed to get owner user {}: {:?}",
                owner_id,
                error
            );

            return None;
        }
    };

    if !user_response.status().is_success() {
        return None;
    }

    let owner = match user_response.json::<DiscordApiUser>().await {
        Ok(user) => user,

        Err(error) => {
            eprintln!(
                "Failed to parse owner user {}: {:?}",
                owner_id,
                error
            );

            return None;
        }
    };

    Some(
        owner
            .global_name
            .unwrap_or(owner.username),
    )
}

pub fn guild_icon_url(guild: &DiscordGuild) -> Option<String> {
    let icon = guild.icon.as_ref()?;

    Some(format!(
        "https://cdn.discordapp.com/icons/{}/{}.png?size=256",
        guild.id,
        icon
    ))
}

pub fn html_escape(value: &str) -> String {
    value
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;")
}