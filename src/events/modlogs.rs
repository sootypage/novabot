use serenity::{
    builder::{CreateEmbed, CreateMessage},
    model::{
        id::ChannelId,
        Timestamp,
    },
    prelude::*,
};

use crate::commands::server::settings::ServerSettings;
use crate::storage;

/// Backwards-compatible logging function for existing moderation commands.
pub async fn log_action(
    ctx: &Context,
    guild_id: u64,
    action: &str,
    moderator_id: u64,
    target_id: u64,
    reason: &str,
) {
    log_action_details(
        ctx,
        guild_id,
        action,
        Some(moderator_id),
        Some(target_id),
        reason,
        None,
        Vec::new(),
    )
    .await;
}

/// General-purpose moderation logger.
///
/// Use this for bans, kicks, warnings, message deletions, bulk clears,
/// timeouts, role changes, and other audit events.
pub async fn log_action_details(
    ctx: &Context,
    guild_id: u64,
    action: &str,
    moderator_id: Option<u64>,
    target_id: Option<u64>,
    reason: &str,
    channel_id: Option<u64>,
    details: Vec<(String, String)>,
) {
    if let Err(error) = crate::commands::community::record_moderation(
        guild_id, action, moderator_id, target_id, channel_id, reason,
    ).await {
        eprintln!("[ModLogs] Failed to record case: {error:#}");
    }
    let settings: ServerSettings =
        match storage::load_json(guild_id, "settings.json") {
            Ok(Some(settings)) => settings,
            Ok(None) => ServerSettings::default(),
            Err(error) => {
                eprintln!(
                    "[ModLogs] Failed to load settings for server {}: {:?}",
                    guild_id, error
                );
                return;
            }
        };

    if !settings.logging_enabled {
        return;
    }

    let log_channel_id = match settings.logging_channel {
        Some(id) => ChannelId::new(id),
        None => {
            eprintln!(
                "[ModLogs] Logging is enabled, but no log channel is configured for server {}.",
                guild_id
            );
            return;
        }
    };

    let action_lower = action.to_ascii_lowercase();

    let (emoji, color) = match action_lower.as_str() {
        a if a.contains("ban") => ("🔨", 0xED4245),
        a if a.contains("kick") => ("👢", 0xE67E22),
        a if a.contains("timeout") || a.contains("mute") => {
            ("🔇", 0xFEE75C)
        }
        a if a.contains("unban") => ("🔓", 0x57F287),
        a if a.contains("warn") => ("⚠️", 0xF1C40F),
        a if a.contains("clear")
            || a.contains("purge")
            || a.contains("delete")
            || a.contains("message") =>
        {
            ("🗑️", 0x5865F2)
        }
        a if a.contains("role") => ("🎭", 0x9B59B6),
        a if a.contains("nickname") => ("✏️", 0x3498DB),
        _ => ("🛡️", 0x5865F2),
    };

    let moderator = moderator_id
        .map(|id| format!("<@{}>\n`{}`", id, id))
        .unwrap_or_else(|| "System / Unknown".to_string());

    let target = target_id
        .map(|id| format!("<@{}>\n`{}`", id, id))
        .unwrap_or_else(|| "Not applicable".to_string());

    let reason = if reason.trim().is_empty() {
        "No reason provided."
    } else {
        reason
    };

    let mut embed = CreateEmbed::new()
        .title(format!("{} Moderation Log: {}", emoji, action))
        .description("A moderation or audit event was recorded.")
        .field("🛡️ Moderator", moderator, true)
        .field("🎯 Target", target, true)
        .field("📝 Reason", truncate(reason, 1024), false)
        .field("🏠 Server ID", format!("`{}`", guild_id), true)
        .color(color)
        .timestamp(Timestamp::now())
        .footer(
            serenity::builder::CreateEmbedFooter::new(
                format!("NovaBot • Audit Logs • {}", guild_id),
            ),
        );

    if let Some(channel_id) = channel_id {
        embed = embed.field(
            "💬 Channel",
            format!("<#{}>\n`{}`", channel_id, channel_id),
            true,
        );
    }

    // Discord allows up to 25 fields in an embed.
    // Reserve space for the standard fields above.
    for (name, value) in details.into_iter().take(20) {
        embed = embed.field(
            truncate(&name, 256),
            truncate(&value, 1024),
            false,
        );
    }

    let message = CreateMessage::new().add_embed(embed);

    if let Err(error) = log_channel_id
        .send_message(&ctx.http, message)
        .await
    {
        eprintln!(
            "[ModLogs] Failed to send log for server {}: {:?}",
            guild_id, error
        );
    }
}

/// Logs a single deleted message.
pub async fn log_message_delete(
    ctx: &Context,
    guild_id: u64,
    moderator_id: Option<u64>,
    author_id: Option<u64>,
    channel_id: u64,
    message_content: &str,
) {
    log_action_details(
        ctx,
        guild_id,
        "Message Deleted",
        moderator_id,
        author_id,
        "A message was deleted.",
        Some(channel_id),
        vec![
            (
                "Deleted Message Content".to_string(),
                if message_content.trim().is_empty() {
                    "[No text content; possibly an attachment or embed]".to_string()
                } else {
                    message_content.to_string()
                },
            ),
        ],
    )
    .await;
}

/// Logs a bulk message clear or purge.
pub async fn log_bulk_delete(
    ctx: &Context,
    guild_id: u64,
    moderator_id: u64,
    channel_id: u64,
    deleted_count: usize,
) {
    log_action_details(
        ctx,
        guild_id,
        "Messages Cleared",
        Some(moderator_id),
        None,
        "A moderator bulk-deleted messages.",
        Some(channel_id),
        vec![(
            "🗑️ Messages Deleted".to_string(),
            deleted_count.to_string(),
        )],
    )
    .await;
}

/// Prevents excessively long strings from exceeding Discord embed limits.
fn truncate(value: &str, max_chars: usize) -> String {
    let mut chars = value.chars();

    let result: String = chars.by_ref().take(max_chars).collect();

    if chars.next().is_some() {
        format!("{}…", result.chars().take(max_chars.saturating_sub(1)).collect::<String>())
    } else {
        result
    }
}
