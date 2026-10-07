use serenity::{
    model::channel::Message,
    prelude::*,
};
use std::collections::HashMap;

pub async fn execute(ctx: &Context, msg: &Message, _args: &[&str]) {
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

    let guild = match guild_id.to_partial_guild(&ctx.http).await {
        Ok(guild) => guild,

        Err(error) => {
            eprintln!("Failed to get server information: {:?}", error);

            let _ = msg
                .channel_id
                .say(
                    &ctx.http,
                    "❌ I couldn't get the server information.",
                )
                .await;

            return;
        }
    };

    let owner_id = guild.owner_id;

    let channels = match guild.channels(&ctx.http).await {
        Ok(channels) => channels,

        Err(error) => {
            eprintln!("Failed to get server channels: {:?}", error);
            HashMap::new()
        }
    };

    let response = format!(
        "🏠 **Server Information**\n\n\
         **Name:** {}\n\
         **Server ID:** `{}`\n\
         **Owner:** <@{}>\n\
         **Members:** {}\n\
         **Channels:** {}\n\
         **Roles:** {}\n",
        guild.name,
        guild.id.get(),
        owner_id.get(),
        guild.approximate_member_count.unwrap_or(0),
        channels.len(),
        guild.roles.len(),
    );

    let _ = msg
        .channel_id
        .say(&ctx.http, response)
        .await;
}