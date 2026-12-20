use std::{
    collections::HashMap,
    env,
    fs,
    path::PathBuf,
    sync::{Mutex, OnceLock},
};

use anyhow::Result;
use serde::{Deserialize, Serialize};
use serenity::{
    builder::{CreateEmbed, CreateMessage},
    model::{
        channel::Message,
        id::ChannelId,
    },
    prelude::Context,
};

use crate::{commands::helpers, storage};

const FILE: &str = "changelog.json";
const DATA_FILE: &str = "changelog.json";

// ============================================================
// CHANGELOG DATA FILE
// ============================================================
//
// The bot reads changelog.json from the working directory first, then
// beside the executable. Format:
//
// {
//   "version": "1.1.0",
//   "title": "Temp voice, giveaways and automod",
//   "added": ["Temp voice channels", "Giveaways"],
//   "changed": ["!play now queues in the background"],
//   "fixed": ["YouTube Music playlists now play correctly"]
// }
//
// Bump "version" and restart the bot — every server that ran
// `!changelog set #channel` gets the announcement once.

#[derive(Debug, Clone, Default, Deserialize, Serialize)]
pub struct Changelog {
    #[serde(default)]
    pub version: String,
    #[serde(default)]
    pub title: String,
    #[serde(default)]
    pub added: Vec<String>,
    #[serde(default)]
    pub changed: Vec<String>,
    #[serde(default)]
    pub fixed: Vec<String>,
}

#[derive(Debug, Default, Clone, Serialize, Deserialize)]
struct GuildConfig {
    channel: Option<u64>,
    #[serde(default)]
    announced_version: Option<String>,
}

static CONFIGS: OnceLock<Mutex<HashMap<u64, GuildConfig>>> = OnceLock::new();

fn configs() -> &'static Mutex<HashMap<u64, GuildConfig>> {
    CONFIGS.get_or_init(|| Mutex::new(HashMap::new()))
}

fn load_config(guild_id: u64) -> Result<GuildConfig> {
    if let Ok(configs) = configs().lock() {
        if let Some(config) = configs.get(&guild_id) {
            return Ok(config.clone());
        }
    }

    let config = storage::load_json::<GuildConfig>(guild_id, FILE)?.unwrap_or_default();

    if let Ok(mut configs) = configs().lock() {
        configs.insert(guild_id, config.clone());
    }

    Ok(config)
}

fn save_config(guild_id: u64, config: &GuildConfig) -> Result<()> {
    storage::save_json(guild_id, FILE, config)?;

    if let Ok(mut configs) = configs().lock() {
        configs.insert(guild_id, config.clone());
    }

    Ok(())
}

/// Finds changelog.json: current directory first (dev / repo root),
/// then beside the executable (deployed binary).
fn changelog_path() -> Option<PathBuf> {
    let name = DATA_FILE;

    if let Ok(dir) = env::current_dir() {
        let candidate = dir.join(name);
        if candidate.is_file() {
            return Some(candidate);
        }
    }

    env::current_exe()
        .ok()?
        .parent()
        .map(|dir| dir.join(name))
        .filter(|path| path.is_file())
}

pub fn load_changelog() -> Result<Changelog> {
    let path = changelog_path()
        .ok_or_else(|| anyhow::anyhow!("changelog.json not found"))?;

    let contents = fs::read_to_string(&path)?;
    Ok(serde_json::from_str(&contents)?)
}

fn changelog_embed(changelog: &Changelog) -> CreateEmbed {
    let mut embed = CreateEmbed::new()
        .title(format!(
            "📋 What's new in v{}",
            if changelog.version.is_empty() {
                "?"
            } else {
                &changelog.version
            }
        ))
        .color(0x57F287);

    if !changelog.title.is_empty() {
        embed = embed.description(format!("**{}**", changelog.title));
    }

    for (name, emoji, items) in [
        ("Added", "🟢", &changelog.added),
        ("Changed", "🟡", &changelog.changed),
        ("Fixed", "🔴", &changelog.fixed),
    ] {
        if !items.is_empty() {
            let text: Vec<String> = items
                .iter()
                .map(|item| format!("{emoji} {item}"))
                .collect();
            embed = embed.field(name, text.join("\n"), false);
        }
    }

    embed
}

/// Posts the latest changelog to every configured server channel,
/// once per version. Called on startup / ready.
pub async fn announce_updates(http: &serenity::http::Http) {
    let changelog = match load_changelog() {
        Ok(changelog) if !changelog.version.is_empty() => changelog,
        Ok(_) => return,
        Err(error) => {
            eprintln!("[Changelog] Could not load changelog.json: {error:#}");
            return;
        }
    };

    let Ok(directory) = storage::storage_directory() else {
        return;
    };
    let Ok(entries) = fs::read_dir(directory) else {
        return;
    };

    for entry in entries.flatten() {
        let Ok(guild_id) = entry.file_name().to_string_lossy().parse::<u64>() else {
            continue;
        };

        let config = match load_config(guild_id) {
            Ok(config) => config,
            Err(_) => continue,
        };

        let Some(channel_id) = config.channel.map(ChannelId::new) else {
            continue;
        };

        if config.announced_version.as_deref() == Some(changelog.version.as_str()) {
            continue;
        }

        match channel_id
            .send_message(http, CreateMessage::new().add_embed(changelog_embed(&changelog)))
            .await
        {
            Ok(_) => {
                let mut config = config;
                config.announced_version = Some(changelog.version.clone());
                if let Err(error) = save_config(guild_id, &config) {
                    eprintln!("[Changelog] Failed to save config for {guild_id}: {error:#}");
                }
                println!("[Changelog] Announced v{} to guild {guild_id}", changelog.version);
            }
            Err(error) => {
                eprintln!("[Changelog] Failed to announce to guild {guild_id}: {error}");
            }
        }
    }
}

// ============================================================
// !changelog COMMAND
// ============================================================

pub async fn command(ctx: &Context, msg: &Message, args: &[&str]) {
    let Some(guild_id) = msg.guild_id else {
        let _ = msg
            .channel_id
            .say(&ctx.http, "This command can only be used in a server.")
            .await;
        return;
    };

    match args.first().map(|arg| arg.to_lowercase()).as_deref() {
        Some("set") => {
            if !require_manage_guild(ctx, msg).await {
                return;
            }

            let channel_id = match args.get(1).map(|arg| helpers::parse_channel_id(arg)) {
                Some(id) if id != 0 => ChannelId::new(id),
                _ => {
                    reply(
                        ctx,
                        msg,
                        "Usage: `!changelog set #channel` — I'll post update notes there.",
                    )
                    .await;
                    return;
                }
            };

            let mut config = load_config(guild_id.get()).unwrap_or_default();
            config.channel = Some(channel_id.get());

            match save_config(guild_id.get(), &config) {
                Ok(()) => {
                    reply(
                        ctx,
                        msg,
                        &format!(
                            "Changelog channel set to <#{channel_id}>. I'll post update notes there when the bot version changes."
                        ),
                    )
                    .await;
                }
                Err(error) => {
                    eprintln!("[Changelog] Failed to save config: {error:#}");
                    reply(ctx, msg, "Couldn't save the changelog configuration.").await;
                }
            }
        }

        Some("disable") | Some("off") => {
            if !require_manage_guild(ctx, msg).await {
                return;
            }

            let mut config = load_config(guild_id.get()).unwrap_or_default();
            config.channel = None;
            let _ = save_config(guild_id.get(), &config);

            reply(ctx, msg, "Changelog announcements disabled.").await;
        }

        Some("status") => {
            let config = load_config(guild_id.get()).unwrap_or_default();
            let channel_text = config
                .channel
                .map(|id| format!("<#{id}>"))
                .unwrap_or_else(|| "Not configured".to_string());
            let version_text = config
                .announced_version
                .map(|v| format!("v{v}"))
                .unwrap_or_else(|| "Nothing announced yet".to_string());

            reply(
                ctx,
                msg,
                &format!(
                    "**Changelog**\nChannel: {channel_text}\nLast announced: {version_text}\n\nCommands: `!changelog set #channel` · `!changelog disable` · `!changelog latest`"
                ),
            )
            .await;
        }

        _ => {
            // `!changelog` / `!changelog latest` — post the current notes here.
            match load_changelog() {
                Ok(changelog) => {
                    if let Err(error) = msg
                        .channel_id
                        .send_message(
                            &ctx.http,
                            CreateMessage::new().add_embed(changelog_embed(&changelog)),
                        )
                        .await
                    {
                        eprintln!("[Changelog] Failed to send embed: {error}");
                    }
                }
                Err(error) => {
                    reply(
                        ctx,
                        msg,
                        &format!("Couldn't load changelog.json: {error}"),
                    )
                    .await;
                }
            }
        }
    }
}

async fn require_manage_guild(ctx: &Context, msg: &Message) -> bool {
    let Some(guild_id) = msg.guild_id else {
        return false;
    };

    match ctx.http.get_guild(guild_id).await {
        Ok(guild) if guild.owner_id == msg.author.id => return true,
        _ => {}
    }

    match ctx.http.get_member(guild_id, msg.author.id).await {
        Ok(member) => match member.permissions(&ctx.cache) {
            Ok(permissions) => {
                if permissions.manage_guild() {
                    return true;
                }
            }
            Err(_) => {}
        },
        Err(_) => {}
    }

    let _ = msg
        .channel_id
        .say(
            &ctx.http,
            "You need the **Manage Server** permission to configure the changelog channel.",
        )
        .await;

    false
}

async fn reply(ctx: &Context, msg: &Message, text: &str) {
    if let Err(error) = msg.channel_id.say(&ctx.http, text).await {
        eprintln!("[Changelog] Failed to reply: {error:?}");
    }
}
