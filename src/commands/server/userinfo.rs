use serenity::{
    builder::{CreateEmbed, CreateMessage},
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
            let embed = CreateEmbed::new()
                .title("❌ Server Only")
                .description("This command can only be used inside a server.")
                .color(0xED4245);

            let _ = msg
                .channel_id
                .send_message(&ctx.http, CreateMessage::new().add_embed(embed))
                .await;
            return;
        }
    };

    let user_id = match args.first() {
        Some(input) => {
            let cleaned = input
                .trim_start_matches("<@")
                .trim_start_matches('!')
                .trim_end_matches('>');

            match cleaned.parse::<u64>() {
                Ok(id) => UserId::new(id),
                Err(_) => {
                    let embed = CreateEmbed::new()
                        .title("❌ Invalid User")
                        .description("Usage: `!userinfo [@user]`")
                        .color(0xED4245);

                    let _ = msg
                        .channel_id
                        .send_message(
                            &ctx.http,
                            CreateMessage::new().add_embed(embed),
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
            eprintln!("[UserInfo] Failed to fetch user: {:?}", error);

            let embed = CreateEmbed::new()
                .title("❌ User Not Found")
                .description("I couldn't retrieve that user's information.")
                .color(0xED4245);

            let _ = msg
                .channel_id
                .send_message(&ctx.http, CreateMessage::new().add_embed(embed))
                .await;
            return;
        }
    };

    let member = match guild_id.member(&ctx.http, user_id).await {
        Ok(member) => member,
        Err(_) => {
            let embed = CreateEmbed::new()
                .title("❌ Member Not Found")
                .description("That user is not a member of this server.")
                .color(0xED4245);

            let _ = msg
                .channel_id
                .send_message(&ctx.http, CreateMessage::new().add_embed(embed))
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

    let embed = CreateEmbed::new()
        .title("👤 User Information")
        .description(format!("Information for **{}**", display_name))
        .thumbnail(user.face())
        .field("👤 Username", user.name.clone(), true)
        .field("✨ Display Name", display_name, true)
        .field("🏷️ Server Nickname", nickname, true)
        .field("🆔 User ID", format!("`{}`", user.id.get()), false)
        .field("📅 Account Created", created_at, false)
        .field("📥 Joined Server", joined_at, false)
        .field(
            "🤖 Bot Account",
            if user.bot { "Yes" } else { "No" },
            true,
        )
        .color(0x5865F2)
        .footer(serenity::builder::CreateEmbedFooter::new(
            format!("Requested by {}", msg.author.name),
        ))
        .timestamp(serenity::model::Timestamp::now());

    if let Err(error) = msg
        .channel_id
        .send_message(&ctx.http, CreateMessage::new().add_embed(embed))
        .await
    {
        eprintln!("[UserInfo] Failed to send embed: {:?}", error);
    }
}