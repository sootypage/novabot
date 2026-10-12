use serenity::{
    builder::GetMessages,
    model::prelude::*,
    prelude::*,
};

use std::time::Duration;

pub async fn run(ctx: &Context, msg: &Message, args: &[&str]) {
    let Some(guild_id) = msg.guild_id else {
        return;
    };

    // Check the command user's permissions.
    let member = match guild_id.member(&ctx.http, msg.author.id).await {
        Ok(member) => member,
        Err(_) => return,
    };

    let permissions = match member.permissions(&ctx.cache) {
        Ok(permissions) => permissions,
        Err(_) => return,
    };

    if !permissions.manage_messages() {
        let _ = msg
            .reply(
                &ctx.http,
                "You need the **Manage Messages** permission to use this command.",
            )
            .await;
        return;
    }

    // Validate the requested message count.
    let amount = match args.first().and_then(|arg| arg.parse::<u8>().ok()) {
        Some(amount) if (1..=100).contains(&amount) => amount,
        _ => {
            let _ = msg.reply(&ctx.http, "Usage: `!clear <1-100>`").await;
            return;
        }
    };

    // Check the bot's permissions.
    let bot_user_id = ctx.cache.current_user().id;

    let bot_member = match guild_id.member(&ctx.http, bot_user_id).await {
        Ok(member) => member,
        Err(_) => {
            let _ = msg
                .reply(&ctx.http, "I couldn't check my server permissions.")
                .await;
            return;
        }
    };

    let bot_permissions = match bot_member.permissions(&ctx.cache) {
        Ok(permissions) => permissions,
        Err(_) => return,
    };

    if !bot_permissions.manage_messages() {
        let _ = msg
            .reply(
                &ctx.http,
                "I need the **Manage Messages** permission to do that.",
            )
            .await;
        return;
    }

    let channel_id = msg.channel_id;

    // Retrieve the requested messages.
    let messages = match channel_id
        .messages(&ctx.http, GetMessages::new().limit(amount))
        .await
    {
        Ok(messages) => messages,
        Err(_) => {
            let _ = msg
                .reply(&ctx.http, "I couldn't retrieve the messages.")
                .await;
            return;
        }
    };

    if messages.is_empty() {
        let _ = msg
            .reply(&ctx.http, "There are no messages to delete.")
            .await;
        return;
    }

    let deleted_count = messages.len();

    // Try bulk deletion first. Discord rejects bulk deletion when
    // messages are older than two weeks, so fall back to individual deletion.
    match channel_id.delete_messages(&ctx.http, &messages).await {
        Ok(()) => {
            let confirmation = channel_id
                .say(
                    &ctx.http,
                    format!("Deleted **{}** messages.", deleted_count),
                )
                .await;

            if let Ok(confirmation) = confirmation {
                tokio::time::sleep(Duration::from_secs(5)).await;
                let _ = confirmation.delete(&ctx.http).await;
            }
        }

        Err(_) => {
            let mut deleted = 0usize;

            for message in messages {
                if message.delete(&ctx.http).await.is_ok() {
                    deleted += 1;
                }
            }

            let confirmation = channel_id
                .say(
                    &ctx.http,
                    format!("Deleted **{}** messages.", deleted),
                )
                .await;

            if let Ok(confirmation) = confirmation {
                tokio::time::sleep(Duration::from_secs(5)).await;
                let _ = confirmation.delete(&ctx.http).await;
            }
        }
    }
}