use serenity::{
    builder::{CreateEmbed, CreateMessage},
    model::{channel::Message, id::UserId},
    prelude::Context,
};

use crate::commands::helpers::parse_user_id;

pub async fn execute(ctx: &Context, msg: &Message, args: &[&str]) {
    let user = match args {
        [] => msg.author.clone(),
        [target] if parse_user_id(target) != 0 => {
            match UserId::new(parse_user_id(target)).to_user(&ctx.http).await {
                Ok(user) => user,
                Err(_) => {
                    let _ = msg
                        .channel_id
                        .say(&ctx.http, "I couldn't find that user.")
                        .await;
                    return;
                }
            }
        }
        _ => {
            let _ = msg
                .channel_id
                .say(&ctx.http, "Usage: `!avatar [@user or user ID]`")
                .await;
            return;
        }
    };

    let avatar = user.face();
    let embed = CreateEmbed::new()
        .title(format!("{}'s avatar", user.name))
        .url(&avatar)
        .image(&avatar)
        .color(0x5865F2);

    if let Err(error) = msg
        .channel_id
        .send_message(&ctx.http, CreateMessage::new().add_embed(embed))
        .await
    {
        eprintln!("[Avatar] Failed to send avatar embed: {error}");
    }
}
