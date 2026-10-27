use serenity::prelude::*;
use serenity::model::channel::Message;

use crate::commands::economy::storage;

pub async fn execute(ctx: &Context, msg: &Message, args: &[&str]) {
    if args.len() < 2 {
        let _ = msg
            .channel_id
            .say(&ctx.http, "Usage: `!give @user <amount>`")
            .await;
        return;
    }

    let user_id = msg.author.id.get();
    let mut sender_data = storage::load_user(user_id);

    // Parse the amount (second argument)
    let amount: u64 = match args[1].parse() {
        Ok(n) => n,
        Err(_) => {
            let _ = msg
                .channel_id
                .say(&ctx.http, "Invalid amount. Usage: `!give @user <amount>`")
                .await;
            return;
        }
    };

    if amount == 0 {
        let _ = msg
            .channel_id
            .say(&ctx.http, "You must give at least 1 coin.")
            .await;
        return;
    }

    if amount > sender_data.wallet {
        let _ = msg
            .channel_id
            .say(&ctx.http, "You don't have enough coins in your wallet.")
            .await;
        return;
    }

    // Parse the user mention (first argument)
    let target_user_id = match args[0].strip_prefix("<@").and_then(|s| s.strip_suffix(">")) {
        Some(id) => match id.parse::<u64>() {
            Ok(n) => n,
            Err(_) => {
                let _ = msg
                    .channel_id
                    .say(&ctx.http, "Invalid user mention.")
                    .await;
                return;
            }
        },
        None => {
            let _ = msg
                .channel_id
                .say(&ctx.http, "Invalid user mention. Use @user")
                .await;
            return;
        }
    };

    if target_user_id == user_id {
        let _ = msg
            .channel_id
            .say(&ctx.http, "You cannot give coins to yourself.")
            .await;
        return;
    }

    // Transfer coins
    sender_data.wallet -= amount;
    storage::save_user(user_id, &sender_data);

    let mut receiver_data = storage::load_user(target_user_id);
    receiver_data.wallet += amount;
    storage::save_user(target_user_id, &receiver_data);

    let _ = msg
        .channel_id
        .say(
            &ctx.http,
            format!("💰 You gave {} coins to <@{}>. Your new balance: {}", amount, target_user_id, sender_data.wallet),
        )
        .await;
}
