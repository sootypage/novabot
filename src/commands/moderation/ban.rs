use serenity::{
    model::channel::Message,
    prelude::*,
};

use crate::events::modlogs;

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

    if !permissions.ban_members() {
        let _ = msg
            .channel_id
            .say(
                &ctx.http,
                "❌ You need the **Ban Members** permission to use this command.",
            )
            .await;
        return;
    }

    let user_id = match args.first() {
        Some(id) => match id.parse::<u64>() {
            Ok(id) => serenity::model::id::UserId::new(id),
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
                    "❌ Usage: `!ban <user_id> [reason]`",
                )
                .await;
            return;
        }
    };

    let reason = if args.len() > 1 {
        args[1..].join(" ")
    } else {
        "No reason provided".to_string()
    };

    match guild_id
        .ban_with_reason(&ctx.http, user_id, 0, &reason)
        .await
    {
        Ok(_) => {
            // Write to mod logs.
            modlogs::log_action(
                ctx,
                guild_id.get(),
                "Ban",
                msg.author.id.get(),
                user_id.get(),
                &reason,
            )
            .await;

            let _ = msg
                .channel_id
                .say(
                    &ctx.http,
                    format!(
                        "🔨 Successfully banned <@{}>.\n**Reason:** {}",
                        user_id.get(),
                        reason
                    ),
                )
                .await;
        }

        Err(error) => {
            eprintln!("Failed to ban {}: {:?}", user_id.get(), error);

            let _ = msg
                .channel_id
                .say(
                    &ctx.http,
                    format!(
                        "❌ I couldn't ban that user.\n\nDiscord error: `{}`",
                        error
                    ),
                )
                .await;
        }
    }
}