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
                .say(
                    &ctx.http,
                    "❌ This command can only be used in a server.",
                )
                .await;
            return;
        }
    };

    // Get the member using the command.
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

    // Check Kick Members permission.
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

    if !permissions.kick_members() {
        let _ = msg
            .channel_id
            .say(
                &ctx.http,
                "❌ You need the **Kick Members** permission to use this command.",
            )
            .await;
        return;
    }

    // Get target user.
    let target = match args.first() {
        Some(user) => user,
        None => {
            let _ = msg
                .channel_id
                .say(
                    &ctx.http,
                    "❌ Usage: `!kick @user [reason]`",
                )
                .await;
            return;
        }
    };

    // Support Discord mentions such as <@123456789>.
    let cleaned_id = target
        .trim_start_matches("<@")
        .trim_start_matches('!')
        .trim_end_matches('>');

    let user_id = match cleaned_id.parse::<u64>() {
        Ok(id) => UserId::new(id),

        Err(_) => {
            let _ = msg
                .channel_id
                .say(
                    &ctx.http,
                    "❌ Please mention a valid user to kick.",
                )
                .await;
            return;
        }
    };

    // Get reason.
    let reason = if args.len() > 1 {
        args[1..].join(" ")
    } else {
        "No reason provided".to_string()
    };

    // Kick the user.
    match guild_id
        .kick_with_reason(&ctx.http, user_id, &reason)
        .await
    {
        Ok(_) => {
            // Write to moderation logs only after the kick succeeds.
            modlogs::log_action(
                ctx,
                guild_id.get(),
                "Kick",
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
                        "✅ <@{}> has been kicked.\n**Reason:** {}",
                        user_id.get(),
                        reason
                    ),
                )
                .await;
        }

        Err(error) => {
            eprintln!(
                "Failed to kick user {}: {:?}",
                user_id.get(),
                error
            );

            let _ = msg
                .channel_id
                .say(
                    &ctx.http,
                    "❌ I couldn't kick that user. Check my permissions and role position.",
                )
                .await;
        }
    }
}