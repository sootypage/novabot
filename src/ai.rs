use anyhow::{anyhow, Context as AnyhowContext, Result};
use reqwest::Client;
use serde_json::{json, Value};
use serenity::{
    model::{
        channel::Message,
        id::{ChannelId, GuildId, UserId},
    },
    prelude::*,
};
use std::{
    collections::HashMap,
    env,
    sync::{OnceLock, RwLock},
};

// ============================================================
// OUTBACK AI CONFIGURATION
// ============================================================

const DEFAULT_API_URL: &str = "http://localhost:8001/api/chat";

const DISCORD_MESSAGE_LIMIT: usize = 1900;

// ============================================================
// SETTINGS AND CONVERSATION HISTORY
// ============================================================

#[derive(Clone)]
struct GuildAiSettings {
    enabled: bool,
    channel_id: Option<ChannelId>,
}

impl Default for GuildAiSettings {
    fn default() -> Self {
        Self {
            enabled: true,
            channel_id: None,
        }
    }
}

static GUILD_SETTINGS: OnceLock<RwLock<HashMap<GuildId, GuildAiSettings>>> =
    OnceLock::new();

fn guild_settings() -> &'static RwLock<HashMap<GuildId, GuildAiSettings>> {
    GUILD_SETTINGS.get_or_init(|| RwLock::new(HashMap::new()))
}

fn get_settings(guild_id: GuildId) -> GuildAiSettings {
    guild_settings()
        .read()
        .ok()
        .and_then(|settings| settings.get(&guild_id).cloned())
        .unwrap_or_default()
}

fn update_settings(
    guild_id: GuildId,
    update: impl FnOnce(&mut GuildAiSettings),
) {
    if let Ok(mut settings) = guild_settings().write() {
        let settings = settings.entry(guild_id).or_default();
        update(settings);
    }
}

// ============================================================
// OUTBACK AI API
// ============================================================

async fn ask_outback_ai(message: &str) -> Result<String> {
    let api_url = env::var("OUTBACK_AI_API_URL")
        .unwrap_or_else(|_| DEFAULT_API_URL.to_string());

    let api_key = env::var("OUTBACK_AI_API_KEY")
        .context("OUTBACK_AI_API_KEY is missing from your .env file")?;

    if api_key.trim().is_empty() {
        return Err(anyhow!(
            "OUTBACK_AI_API_KEY is empty. Add your API key to .env."
        ));
    }

    let client = Client::new();

    let response = client
        .post(&api_url)
        .header("Authorization", format!("Bearer {}", api_key))
        .header("Content-Type", "application/json")
        .json(&json!({
            "messages": [
                { "role": "user", "content": message }
            ]
        }))
        .send()
        .await
        .context("Could not connect to the Outback AI API")?;

    let status = response.status();
    let body = response
        .text()
        .await
        .context("Could not read the Outback AI response")?;

    if !status.is_success() {
        return Err(anyhow!(
            "Outback AI returned HTTP {}: {}",
            status,
            body
        ));
    }

    let result: Value = serde_json::from_str(&body)
        .context("Outback AI returned invalid JSON")?;

    // New API format: {"reply": "..."}
    if let Some(reply) = result["reply"].as_str() {
        let reply = reply.trim();

        if reply.is_empty() {
            return Err(anyhow!("Outback AI returned an empty response"));
        }

        return Ok(reply.to_string());
    }

    Err(anyhow!(
        "Outback AI did not return a 'reply' field. Response: {}",
        body
    ))
}

// ============================================================
// DISCORD MESSAGE HELPERS
// ============================================================

fn split_message(text: &str, max_chars: usize) -> Vec<String> {
    let mut output = Vec::new();
    let mut current = String::new();

    for line in text.split('\n') {
        let addition = if current.is_empty() {
            line.to_string()
        } else {
            format!("\n{}", line)
        };

        if current.chars().count() + addition.chars().count() <= max_chars {
            current.push_str(&addition);
            continue;
        }

        if !current.is_empty() {
            output.push(current);
            current = String::new();
        }

        // Split long individual lines without breaking UTF-8 characters.
        let mut remaining = line;

        while remaining.chars().count() > max_chars {
            let split_at = remaining
                .char_indices()
                .nth(max_chars)
                .map(|(index, _)| index)
                .unwrap_or(remaining.len());

            let piece = remaining[..split_at].to_string();
            output.push(piece);
            remaining = &remaining[split_at..];
        }

        current.push_str(remaining);
    }

    if !current.is_empty() {
        output.push(current);
    }

    if output.is_empty() {
        output.push("I couldn't generate a response.".to_string());
    }

    output
}

async fn send_long_message(
    ctx: &Context,
    msg: &Message,
    text: &str,
) -> Result<()> {
    for part in split_message(text, DISCORD_MESSAGE_LIMIT) {
        msg.channel_id
            .say(&ctx.http, part)
            .await
            .context("Failed to send an AI response to Discord")?;
    }

    Ok(())
}

fn remove_bot_mention(content: &str, bot_id: UserId) -> String {
    let normal = format!("<@{}>", bot_id.get());
    let nickname = format!("<@!{}>", bot_id.get());

    content
        .replace(&normal, "")
        .replace(&nickname, "")
        .trim()
        .to_string()
}

// ============================================================
// AI MESSAGE HANDLER
// ============================================================

pub async fn handle_message(ctx: &Context, msg: &Message) {
    if msg.author.bot {
        return;
    }

    let guild_id = match msg.guild_id {
        Some(id) => id,
        None => return,
    };

    let settings = get_settings(guild_id);

    if !settings.enabled {
        return;
    }

    let bot_id = ctx.cache.current_user().id;

    let mentioned_bot = msg.mentions.iter().any(|user| user.id == bot_id);

    let is_ai_channel = settings.channel_id == Some(msg.channel_id);

    // Only respond in the configured AI channel or when mentioned.
    if !mentioned_bot && !is_ai_channel {
        return;
    }

    let question = remove_bot_mention(&msg.content, bot_id);

    if question.is_empty() {
        if mentioned_bot {
            let _ = msg
                .channel_id
                .say(
                    &ctx.http,
                    "Hey! I'm Outback AI. What would you like to know?",
                )
                .await;
        }
        return;
    }

    let response = match ask_outback_ai(&question).await {
        Ok(answer) => answer,
        Err(error) => {
            eprintln!("[Outback AI] Request failed: {:#}", error);

            let _ = msg
                .channel_id
                .say(
                    &ctx.http,
                    "Sorry, I can't reply right now — the AI appears to be offline or unreachable. Please try again later.",
                )
                .await;

            return;
        }
    };

    if let Err(error) = send_long_message(ctx, msg, &response).await {
        eprintln!("[Outback AI] Discord send failed: {:#}", error);
    }
}

// ============================================================
// !ai COMMAND
// ============================================================

pub async fn execute_command(
    ctx: &Context,
    msg: &Message,
    args: &[&str],
) {
    let guild_id = match msg.guild_id {
        Some(id) => id,
        None => {
            let _ = msg
                .reply(&ctx.http, "The AI command can only be used in a server.")
                .await;
            return;
        }
    };

    let mut parts = args.iter().copied();
    let subcommand = parts.next().unwrap_or("help").to_lowercase();

    match subcommand.as_str() {
        "help" => {
            let help = concat!(
                "**Outback AI commands**\n",
                "`!ai setup` - Set this channel as the AI channel\n",
                "`!ai setup #channel` - Set a specific AI channel\n",
                "`!ai on` - Enable AI replies for this server\n",
                "`!ai off` - Disable AI replies for this server\n",
                "`!ai status` - Show the current AI configuration\n",
                "`!ai help` - Show this help message\n\n",
                "You can also mention NovaBot to talk to Outback AI."
            );

            let _ = msg.channel_id.say(&ctx.http, help).await;
        }

        "setup" => {
            if !is_server_manager(ctx, msg).await {
                let _ = msg
                    .reply(
                        &ctx.http,
                        "You need the **Manage Server** permission to configure the AI channel.",
                    )
                    .await;
                return;
            }

            let mentioned_channel = msg
                .content
                .split_whitespace()
                .find_map(|word| parse_channel_id(word));

            let channel_id = mentioned_channel
                .or_else(|| parts.next().and_then(parse_channel_id))
                .unwrap_or(msg.channel_id);

            update_settings(guild_id, |settings| {
                settings.channel_id = Some(channel_id);
                settings.enabled = true;
            });

            let _ = msg
                .channel_id
                .say(
                    &ctx.http,
                    format!(
                        "Outback AI is enabled. AI-channel replies are configured for <#{}>.",
                        channel_id.get()
                    ),
                )
                .await;
        }

        "on" => {
            if !is_server_manager(ctx, msg).await {
                let _ = msg
                    .reply(
                        &ctx.http,
                        "You need the **Manage Server** permission to change this setting.",
                    )
                    .await;
                return;
            }

            update_settings(guild_id, |settings| {
                settings.enabled = true;
            });

            let _ = msg
                .channel_id
                .say(&ctx.http, "Outback AI has been enabled for this server.")
                .await;
        }

        "off" => {
            if !is_server_manager(ctx, msg).await {
                let _ = msg
                    .reply(
                        &ctx.http,
                        "You need the **Manage Server** permission to change this setting.",
                    )
                    .await;
                return;
            }

            update_settings(guild_id, |settings| {
                settings.enabled = false;
            });

            let _ = msg
                .channel_id
                .say(&ctx.http, "Outback AI has been disabled for this server.")
                .await;
        }

        "status" => {
            let settings = get_settings(guild_id);

            let channel = match settings.channel_id {
                Some(channel_id) => format!("<#{}>", channel_id.get()),
                None => "Not configured".to_string(),
            };

            let enabled = if settings.enabled { "Enabled" } else { "Disabled" };

            let _ = msg
                .channel_id
                .say(
                    &ctx.http,
                    format!(
                        "**Outback AI status**\nEnabled: {}\nAI channel: {}\nAPI: Outback AI",
                        enabled, channel
                    ),
                )
                .await;
        }

        "clear" => {
            let _ = msg
                .channel_id
                .say(&ctx.http, "Conversation history is not supported with the new API format.")
                .await;
        }

        _ => {
            let _ = msg
                .channel_id
                .say(
                    &ctx.http,
                    "Unknown AI command. Use `!ai help` to see available commands.",
                )
                .await;
        }
    }
}

// ============================================================
// PERMISSION AND CHANNEL HELPERS
// ============================================================

async fn is_server_manager(ctx: &Context, msg: &Message) -> bool {
    let Some(guild_id) = msg.guild_id else {
        return false;
    };

    if let Ok(guild) = ctx.http.get_guild(guild_id).await {
        if guild.owner_id == msg.author.id {
            return true;
        }
    }

    match ctx.http.get_member(guild_id, msg.author.id).await {
        Ok(member) => match member.permissions(&ctx.cache) {
            Ok(permissions) => permissions.manage_guild(),
            Err(_) => false,
        },
        Err(error) => {
            eprintln!(
                "[Outback AI] Could not check member permissions: {}",
                error
            );
            false
        }
    }
}

fn parse_channel_id(value: &str) -> Option<ChannelId> {
    let cleaned = value
        .trim()
        .trim_start_matches("<#")
        .trim_end_matches('>');

    cleaned.parse::<u64>().ok().map(ChannelId::new)
}

