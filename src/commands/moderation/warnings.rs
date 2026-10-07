use serenity::{
    model::channel::Message,
    prelude::*,
};

use crate::storage;

use super::warn::Warning;

pub async fn execute(ctx: &Context, msg: &Message, args: &[&str]) {
    let guild_id = match msg.guild_id {
        Some(id) => id,
        None => {
            let _ = msg
                .channel_id
                .say(&ctx.http, "❌ This command can only be used in a server.")
                .await;
            return;
        }
    };

    // Get the member who used the command.
    let member = match guild_id.member(&ctx.http, msg.author.id).await {
        Ok(member) => member,
        Err(_) => {
            let _ = msg
                .channel_id
                .say(&ctx.http, "❌ I couldn't find you as a server member.")
                .await;
            return;
        }
    };

    // Check permissions.
    let permissions = match member.permissions(&ctx.cache) {
        Ok(permissions) => permissions,
        Err(_) => {
            let _ = msg
                .channel_id
                .say(&ctx.http, "❌ I couldn't check your permissions.")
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

    let user_id = match args.first() {
        Some(id) => match id.parse::<u64>() {
            Ok(id) => id,
            Err(_) => {
                let _ = msg
                    .channel_id
                    .say(&ctx.http, "❌ Invalid Discord user ID.")
                    .await;
                return;
            }
        },

        None => {
            let _ = msg
                .channel_id
                .say(
                    &ctx.http,
                    "❌ Usage: `!warnings <user_id>`",
                )
                .await;
            return;
        }
    };

    // Load warnings.
    let warnings: Vec<Warning> =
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

    // Find warnings for this user.
    let user_warnings: Vec<&Warning> = warnings
        .iter()
        .filter(|warning| warning.user_id == user_id)
        .collect();

    if user_warnings.is_empty() {
        let _ = msg
            .channel_id
            .say(
                &ctx.http,
                format!(
                    "📋 <@{}> has **no warnings** on this server.",
                    user_id
                ),
            )
            .await;

        return;
    }

    let mut response = format!(
        "📋 **Warning History for <@{}>**\n\n",
        user_id
    );

    for (index, warning) in user_warnings.iter().enumerate() {
        let entry = format!(
            "**Warning #{}**\n\
             • **Reason:** {}\n\
             • **Moderator:** <@{}>\n\
             • **Date:** {}\n\
             • **ID:** `{}`\n\n",
            index + 1,
            warning.reason,
            warning.moderator_id,
            warning.timestamp,
            warning.id
        );

        // Keep the Discord message below the 2000 character limit.
        if response.len() + entry.len() > 1900 {
            response.push_str("...and more warnings are stored.");
            break;
        }

        response.push_str(&entry);
    }

    response.push_str(&format!(
        "**Total warnings:** {}",
        user_warnings.len()
    ));

    let _ = msg
        .channel_id
        .say(&ctx.http, response)
        .await;
}