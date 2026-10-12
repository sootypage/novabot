use serenity::prelude::*;
use serenity::model::channel::Message;

use crate::commands::economy::storage;

pub async fn execute(ctx: &Context, msg: &Message, args: &[&str]) {
    if args.is_empty() {
        let _ = msg
            .channel_id
            .say(&ctx.http, "Usage: `!gamble <amount>`")
            .await;
        return;
    }

    let user_id = msg.author.id.get();
    let mut user_data = storage::load_user(user_id);

    let amount: u64 = match args[0].parse() {
        Ok(n) => n,
        Err(_) => {
            let _ = msg
                .channel_id
                .say(&ctx.http, "Invalid amount. Usage: `!gamble <amount>`")
                .await;
            return;
        }
    };

    if amount == 0 {
        let _ = msg
            .channel_id
            .say(&ctx.http, "You must gamble at least 1 coin.")
            .await;
        return;
    }

    if amount > user_data.wallet {
        let _ = msg
            .channel_id
            .say(&ctx.http, "You don't have enough coins in your wallet.")
            .await;
        return;
    }

    // 50% chance to win or lose
    if rand::random::<bool>() {
        // Win - double the amount
        user_data.wallet += amount;
        let _ = msg
            .channel_id
            .say(
                &ctx.http,
                format!("🎉 You won {} coins! Your new balance: {}", amount, user_data.wallet),
            )
            .await;
    } else {
        // Lose
        user_data.wallet -= amount;
        let _ = msg
            .channel_id
            .say(
                &ctx.http,
                format!("😢 You lost {} coins. Your new balance: {}", amount, user_data.wallet),
            )
            .await;
    }

    storage::save_user(user_id, &user_data);
}
