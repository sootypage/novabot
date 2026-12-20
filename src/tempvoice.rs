use std::{
    collections::HashMap,
    sync::{Mutex, OnceLock},
};

use anyhow::Result;
use serde::{Deserialize, Serialize};
use serenity::{
    builder::CreateChannel,
    model::{
        channel::{Channel, ChannelType, GuildChannel},
        voice::VoiceState,
        id::{ChannelId, GuildId, UserId},
    },
    prelude::Context,
};

use crate::{commands::helpers, storage};

const FILE: &str = "tempvoice.json";

#[derive(Debug, Default, Clone, Serialize, Deserialize)]
pub struct TempVoiceConfig {
    pub hub: Option<u64>,
    pub category: Option<u64>,
}

static CONFIGS: OnceLock<Mutex<HashMap<u64, TempVoiceConfig>>> = OnceLock::new();
static CHANNELS: OnceLock<Mutex<HashMap<GuildId, HashMap<ChannelId, UserId>>>> =
    OnceLock::new();

fn configs() -> &'static Mutex<HashMap<u64, TempVoiceConfig>> {
    CONFIGS.get_or_init(|| Mutex::new(HashMap::new()))
}

fn channels() -> &'static Mutex<HashMap<GuildId, HashMap<ChannelId, UserId>>> {
    CHANNELS.get_or_init(|| Mutex::new(HashMap::new()))
}

pub fn load_config(guild_id: u64) -> Result<TempVoiceConfig> {
    if let Ok(configs) = configs().lock() {
        if let Some(config) = configs.get(&guild_id) {
            return Ok(config.clone());
        }
    }

    let config = storage::load_json::<TempVoiceConfig>(guild_id, FILE)?
        .unwrap_or_default();

    if let Ok(mut configs) = configs().lock() {
        configs.insert(guild_id, config.clone());
    }

    Ok(config)
}

pub fn save_config(guild_id: u64, config: &TempVoiceConfig) -> Result<()> {
    storage::save_json(guild_id, FILE, config)?;

    if let Ok(mut configs) = configs().lock() {
        configs.insert(guild_id, config.clone());
    }

    Ok(())
}

fn track_channel(guild_id: GuildId, channel_id: ChannelId, owner: UserId) {
    if let Ok(mut channels) = channels().lock() {
        channels
            .entry(guild_id)
            .or_default()
            .insert(channel_id, owner);
    }
}

fn untrack_channel(guild_id: GuildId, channel_id: ChannelId) {
    if let Ok(mut channels) = channels().lock() {
        if let Some(guild_channels) = channels.get_mut(&guild_id) {
            guild_channels.remove(&channel_id);
            if guild_channels.is_empty() {
                channels.remove(&guild_id);
            }
        }
    }
}

pub fn active_channels(guild_id: GuildId) -> Vec<ChannelId> {
    channels()
        .lock()
        .ok()
        .and_then(|channels| {
            channels
                .get(&guild_id)
                .map(|guild_channels| guild_channels.keys().copied().collect())
        })
        .unwrap_or_default()
}

/// Handles voice state changes: joining the hub creates a personal
/// channel, and empty personal channels are deleted.
pub async fn handle_voice_state(
    ctx: &Context,
    old: Option<&VoiceState>,
    new: &VoiceState,
) {
    let Some(guild_id) = new.guild_id else {
        return;
    };

    if let Err(error) = handle_inner(ctx, guild_id, old, new).await {
        eprintln!("[TempVoice] Voice state handling failed: {error:#}");
    }
}

async fn handle_inner(
    ctx: &Context,
    guild_id: GuildId,
    old: Option<&VoiceState>,
    new: &VoiceState,
) -> Result<()> {
    let config = load_config(guild_id.get())?;

    // Someone joined the hub channel: create their personal channel.
    if let Some(channel_id) = new.channel_id {
        if config.hub == Some(channel_id.get()) {
            if let Err(error) = create_temp_channel(ctx, guild_id, new, &config).await {
                eprintln!("[TempVoice] Could not create channel: {error:#}");
            }
            return Ok(());
        }
    }

    // Someone left a channel (or moved): sweep for empty temp channels.
    if old.and_then(|state| state.channel_id) != new.channel_id {
        sweep_empty(ctx, guild_id).await;
    }

    Ok(())
}

async fn create_temp_channel(
    ctx: &Context,
    guild_id: GuildId,
    state: &VoiceState,
    config: &TempVoiceConfig,
) -> Result<()> {
    let user_id = state.user_id;

    // Don't create a second channel if the user already owns one.
    if let Ok(channels) = channels().lock() {
        if let Some(guild_channels) = channels.get(&guild_id) {
            if guild_channels.values().any(|owner| *owner == user_id) {
                return Ok(());
            }
        }
    }

    let display_name = state
        .member
        .as_ref()
        .and_then(|member| member.nick.as_deref())
        .or_else(|| state.member.as_ref().map(|member| member.user.name.as_str()))
        .unwrap_or("User");

    let name: String = format!("🔊 {display_name}'s channel")
        .chars()
        .take(90)
        .collect();

    let mut builder = CreateChannel::new(name).kind(ChannelType::Voice);

    if let Some(category) = config.category {
        builder = builder.category(ChannelId::new(category));
    }

    // Copy the hub channel's permission overwrites when available.
    if let Some(hub) = config.hub {
        if let Ok(Channel::Guild(hub_channel)) =
            ChannelId::new(hub).to_channel(&ctx.http).await
        {
            let overwrites = hub_channel.permission_overwrites.clone();
            if !overwrites.is_empty() {
                builder = builder.permissions(overwrites);
            }
        }
    }

    let channel: GuildChannel = guild_id.create_channel(&ctx.http, builder).await?;

    if let Err(error) = guild_id
        .move_member(&ctx.http, user_id, channel.id)
        .await
    {
        // Don't leave an empty orphan channel behind.
        let _ = channel.delete(&ctx.http).await;
        return Err(error.into());
    }

    track_channel(guild_id, channel.id, user_id);

    println!(
        "[TempVoice] Created {} for {} in guild {}",
        channel.id, user_id, guild_id
    );

    Ok(())
}

/// Deletes every tracked temp channel that currently has no members.
async fn sweep_empty(ctx: &Context, guild_id: GuildId) {
    let temp_channels = active_channels(guild_id);
    if temp_channels.is_empty() {
        return;
    }

    // Collect occupied voice channels, then drop the cache guard before
    // any awaits (GuildRef is not Send).
    let occupied: Vec<ChannelId> = match ctx.cache.guild(guild_id) {
        Some(guild) => guild
            .voice_states
            .values()
            .filter_map(|state| state.channel_id)
            .collect(),
        None => return,
    };

    for channel_id in temp_channels {
        if occupied.contains(&channel_id) {
            continue;
        }

        match channel_id.to_channel(&ctx.http).await {
            Ok(Channel::Guild(channel)) => {
                if channel.delete(&ctx.http).await.is_ok() {
                    untrack_channel(guild_id, channel_id);
                    println!("[TempVoice] Deleted empty channel {channel_id}");
                }
            }
            _ => {
                // The channel is already gone; stop tracking it.
                untrack_channel(guild_id, channel_id);
            }
        }
    }
}

// ============================================================
// !tempvoice COMMAND
// ============================================================

pub async fn command(
    ctx: &Context,
    msg: &serenity::model::channel::Message,
    args: &[&str],
) {
    let Some(guild_id) = msg.guild_id else {
        let _ = msg
            .channel_id
            .say(&ctx.http, "This command can only be used in a server.")
            .await;
        return;
    };

    let subcommand = args.first().map(|arg| arg.to_lowercase());

    match subcommand.as_deref() {
        Some("setup") => {
            if !require_manage_guild(ctx, msg).await {
                return;
            }

            let hub_id = match args.get(1).map(|arg| helpers::parse_channel_id(arg)) {
                Some(id) if id != 0 => ChannelId::new(id),
                _ => {
                    reply(
                        ctx,
                        msg,
                        "Usage: `!tempvoice setup #voice-channel [#category]`",
                    )
                    .await;
                    return;
                }
            };

            let category = args
                .get(2)
                .map(|arg| helpers::parse_channel_id(arg))
                .filter(|id| *id != 0)
                .map(ChannelId::new);

            let hub = match hub_id.to_channel(&ctx.http).await {
                Ok(Channel::Guild(channel)) if channel.kind == ChannelType::Voice =>
                {
                    channel
                }
                _ => {
                    reply(
                        ctx,
                        msg,
                        "That isn't a voice channel in this server.",
                    )
                    .await;
                    return;
                }
            };

            let config = TempVoiceConfig {
                hub: Some(hub.id.get()),
                category: category.map(|id| id.get()),
            };

            if let Err(error) = save_config(guild_id.get(), &config) {
                eprintln!("[TempVoice] Failed to save config: {error:#}");
                reply(ctx, msg, "Couldn't save the temp voice configuration.").await;
                return;
            }

            let category_text = category
                .map(|id| format!(" under <#{id}>"))
                .unwrap_or_default();

            reply(
                ctx,
                msg,
                &format!(
                    "Temp voice enabled! Join <#{}>{} to create your own channel. It deletes itself when empty.",
                    hub.id, category_text
                ),
            )
            .await;
        }

        Some("disable") | Some("off") => {
            if !require_manage_guild(ctx, msg).await {
                return;
            }

            let config = TempVoiceConfig::default();

            if let Err(error) = save_config(guild_id.get(), &config) {
                eprintln!("[TempVoice] Failed to save config: {error:#}");
            }

            reply(ctx, msg, "Temp voice channels have been disabled.").await;
        }

        _ => {
            let config = load_config(guild_id.get()).unwrap_or_default();
            let active = active_channels(guild_id).len();

            let hub_text = config
                .hub
                .map(|id| format!("<#{id}>"))
                .unwrap_or_else(|| "Not configured".to_string());

            reply(
                ctx,
                msg,
                &format!(
                    "**Temp voice**\nHub channel: {hub_text}\nActive personal channels: {active}\n\nCommands:\n`!tempvoice setup #voice [#category]`\n`!tempvoice disable`"
                ),
            )
            .await;
        }
    }
}

async fn require_manage_guild(ctx: &Context, msg: &serenity::model::channel::Message) -> bool {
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
            "You need the **Manage Server** permission to configure temp voice.",
        )
        .await;

    false
}

async fn reply(ctx: &Context, msg: &serenity::model::channel::Message, text: &str) {
    if let Err(error) = msg.channel_id.say(&ctx.http, text).await {
        eprintln!("[TempVoice] Failed to reply: {error:?}");
    }
}
