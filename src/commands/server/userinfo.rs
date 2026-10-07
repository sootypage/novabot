use serenity::{
    model::{
        channel::Message,
        id::UserId,
    },
    prelude::*,
};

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

    // If no user was provided, show information about the user
    // who used the command.
    let user_id = match args.first() {
        Some(input) => {
            let cleaned = input
                .trim_start_matches("<@")
                .trim_start_matches('!')
                .trim_end_matches('>');

            match cleaned.parse::<u64>() {
                Ok(id) => UserId::new(id),

                Err(_) => {
                    let _ = msg
                        .channel_id
                        .say(
                            &ctx.http,
                            "❌ Invalid user ID or mention.\n\n\
                             Usage: `!userinfo [@user]`",
                        )
                        .await;

                    return;
                }
            }
        }

        None => msg.author.id,
    };

    let user = match user_id.to_user(&ctx.http).await {
        Ok(user) => user,

        Err(error) => {
            eprintln!("Failed to get user information: {:?}", error);

            let _ = msg
                .channel_id
                .say(
                    &ctx.http,
                    "❌ I couldn't find that user.",
                )
                .await;

            return;
        }
    };

    let member = match guild_id.member(&ctx.http, user_id).await {
        Ok(member) => member,

        Err(_) => {
            let _ = msg
                .channel_id
                .say(
                    &ctx.http,
                    "❌ That user is not a member of this server.",
                )
                .await;

            return;
        }
    };

    let joined_at = member
        .joined_at
        .and_then(|date| date.to_rfc3339())
        .unwrap_or_else(|| "Unknown".to_string());

    let created_at = user
        .id
        .created_at()
        .to_rfc3339()
        .unwrap_or_else(|| "Unknown".to_string());

    let nickname = member
        .nick
        .clone()
        .unwrap_or_else(|| "None".to_string());

    let display_name = user
        .global_name
        .clone()
        .unwrap_or_else(|| user.name.clone());

    let response = format!(
        "👤 **User Information**\n\n\
         **Username:** {}\n\
         **Display Name:** {}\n\
         **Nickname:** {}\n\
         **User ID:** `{}`\n\
         **Account Created:** {}\n\
         **Joined Server:** {}\n\
         **Bot:** {}\n",
        user.name,
        display_name,
        nickname,
        user.id.get(),
        created_at,
        joined_at,
        if user.bot { "Yes" } else { "No" },
    );

    let _ = msg
        .channel_id
        .say(&ctx.http, response)
        .await;
}