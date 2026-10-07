use chrono::Utc;
use serde::{Deserialize, Serialize};
use serenity::{
    model::channel::Message,
    prelude::*,
};
use uuid::Uuid;

use crate::events::modlogs;
use crate::storage;

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Warning {
    pub id: String,
    pub user_id: u64,
    pub moderator_id: u64,
    pub reason: String,
    pub timestamp: String,
}

pub async fn execute(ctx: &Context, msg: &Message, args: &[&str]) {
    let guild_id = match msg.guild_id {
        Some(id) => id,
        None => {
            let _ = msg
                .channel_id
                .say(
                    &ctx.http,
                    "❌ This command can only be used in a server.",
                )
                .await;
            return;
        }
    };

    // Get the moderator's member information.
    let member = match guild_id.member(&ctx.http, msg.author.id).await {
        Ok(member) => member,
        Err(_) => {
            let _ = msg
                .channel_id
                .say(
                    &ctx.http,
                    "❌ I couldn't find you as a server member.",
                )
                .await;
            return;
        }
    };

    // Check moderator permissions.
    let permissions = match member.permissions(&ctx.cache) {
        Ok(permissions) => permissions,
        Err(_) => {
            let _ = msg
                .channel_id
                .say(
                    &ctx.http,
                    "❌ I couldn't check your permissions.",
                )
                .await;
            return;
        }
    };

    if !permissions.moderate_members() {
        let _ = msg
            .channel_id
            .say(
                &ctx.http,
                "❌ You need the **Moderate Members** permission to use this command.",
            )
            .await;
        return;
    }

    // Get target user ID.
    let user_id = match args.first() {
        Some(id) => match id.parse::<u64>() {
            Ok(id) => id,
            Err(_) => {
                let _ = msg
                    .channel_id
                    .say(
                        &ctx.http,
                        "❌ Invalid Discord user ID.",
                    )
                    .await;
                return;
            }
        },

        None => {
            let _ = msg
                .channel_id
                .say(
                    &ctx.http,
                    "❌ Usage: `!warn <user_id> <reason>`",
                )
                .await;
            return;
        }
    };

    // Get warning reason.
    let reason = if args.len() > 1 {
        args[1..].join(" ")
    } else {
        "No reason provided".to_string()
    };

    // Load existing warnings.
    let mut warnings: Vec<Warning> =
        match storage::load_json(guild_id.get(), "warnings.json") {
            Ok(Some(warnings)) => warnings,

            Ok(None) => Vec::new(),

            Err(error) => {
                eprintln!("Failed to load warnings: {:?}", error);

                let _ = msg
                    .channel_id
                    .say(
                        &ctx.http,
                        "❌ I couldn't load the server's warning data.",
                    )
                    .await;

                return;
            }
        };

    // Create the new warning.
    let warning = Warning {
        id: Uuid::new_v4().to_string(),
        user_id,
        moderator_id: msg.author.id.get(),
        reason: reason.clone(),
        timestamp: Utc::now().to_rfc3339(),
    };

    warnings.push(warning);

    // Save warnings.
    if let Err(error) =
        storage::save_json(guild_id.get(), "warnings.json", &warnings)
    {
        eprintln!("Failed to save warnings: {:?}", error);

        let _ = msg
            .channel_id
            .say(
                &ctx.http,
                "❌ The warning was created, but I couldn't save it.",
            )
            .await;

        return;
    }

    // Count this user's warnings.
    let user_warning_count = warnings
        .iter()
        .filter(|warning| warning.user_id == user_id)
        .count();

    // Write the action to the moderation log.
    modlogs::log_action(
        ctx,
        guild_id.get(),
        "Warning",
        msg.author.id.get(),
        user_id,
        &reason,
    )
    .await;

    println!(
        "Warning issued | Server: {} | User: {} | Moderator: {} | Reason: {}",
        guild_id.get(),
        user_id,
        msg.author.name,
        reason
    );

    // Tell the moderator the warning was successful.
    let _ = msg
        .channel_id
        .say(
            &ctx.http,
            format!(
                "⚠️ <@{}> has been warned.\n\
                 **Reason:** {}\n\
                 **Total warnings:** {}",
                user_id,
                reason,
                user_warning_count
            ),
        )
        .await;
}