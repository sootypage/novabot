use serenity::{
    builder::EditChannel,
    model::prelude::*,
    prelude::*,
};

pub async fn run(ctx: &Context, msg: &Message, args: &[&str]) {
    let Some(guild_id) = msg.guild_id else {
        return;
    };

    let member = match guild_id.member(&ctx.http, msg.author.id).await {
        Ok(member) => member,
        Err(_) => return,
    };

    let permissions = match member.permissions(&ctx.cache) {
        Ok(permissions) => permissions,
        Err(_) => return,
    };

    if !permissions.manage_channels() {
        let _ = msg.reply(
            &ctx.http,
            "You need the **Manage Channels** permission to use slowmode.",
        ).await;
        return;
    }

    let Some(value) = args.first() else {
        let _ = msg.reply(
            &ctx.http,
            "Usage: `!slowmode <seconds|off>` (0-21600 seconds)",
        ).await;
        return;
    };

    let seconds = if value.eq_ignore_ascii_case("off") {
        0
    } else {
        match value.parse::<u16>() {
            Ok(seconds) if seconds <= 21600 => seconds,
            _ => {
                let _ = msg.reply(
                    &ctx.http,
                    "Enter a number from `0` to `21600`, or use `!slowmode off`.",
                ).await;
                return;
            }
        }
    };

    let channel_id = msg.channel_id;

    match channel_id.edit(
        &ctx.http,
        EditChannel::new().rate_limit_per_user(seconds),
    ).await {
        Ok(_) => {
            let response = if seconds == 0 {
                "Slowmode has been **disabled**.".to_string()
            } else {
                format!("Slowmode set to **{} seconds**.", seconds)
            };

            let _ = msg.channel_id.say(&ctx.http, response).await;
        }
        Err(error) => {
            eprintln!("Failed to change slowmode: {error}");

            let _ = msg.reply(
                &ctx.http,
                "I couldn't change slowmode. Check that I have permission to manage this channel.",
            ).await;
        }
    }
}