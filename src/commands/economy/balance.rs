use serenity::{model::prelude::*, prelude::*};

use super::storage;

pub async fn execute(ctx: &Context, msg: &Message, args: &[&str]) {
    let user_id = if let Some(user) = msg.mentions.first() {
        user.id.get()
    } else if let Some(id) = args.first().and_then(|s| {
        s.trim_matches(|c| c == '<' || c == '@' || c == '!' || c == '>').parse::<u64>().ok()
    }) {
        id
    } else {
        msg.author.id.get()
    };

    let user_data = storage::load_user(user_id);

    let _ = msg.channel_id.say(
        &ctx.http,
        format!(
            "<@{}>'s balance:\n💰 Wallet: **${}**\n🏦 Bank: **${}**\n💎 Total: **${}**",
            user_id,
            user_data.wallet,
            user_data.bank,
            user_data.wallet + user_data.bank
        ),
    ).await;
}