use serenity::{
    model::{
        channel::Message,
        id::UserId,
    },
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
            Ok(id) => UserId::new(id),
            Err(_) => {
                let _ = msg
                    .channel_id
                    .say(
                        &ctx.http,
                        "❌ Invalid user ID. Please provide a valid Discord user ID.",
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
                    "❌ Usage: `!unban <user_id>`",
                )
                .await;
            return;
        }
    };

    match guild_id.unban(&ctx.http, user_id).await {
        Ok(_) => {
            // Write to mod logs.
            modlogs::log_action(
                ctx,
                guild_id.get(),
                "Unban",
                msg.author.id.get(),
                user_id.get(),
                "User unbanned",
            )
            .await;

            let _ = msg
                .channel_id
                .say(
                    &ctx.http,
                    format!("✅ Successfully unbanned <@{}>.", user_id.get()),
                )
                .await;
        }

        Err(error) => {
            eprintln!("Failed to unban {}: {:?}", user_id.get(), error);

            let _ = msg
                .channel_id
                .say(
                    &ctx.http,
                    format!(
                        "❌ I couldn't unban that user.\n\nDiscord error: `{}`",
                        error
                    ),
                )
                .await;
        }
    }
}