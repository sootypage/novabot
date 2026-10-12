use serenity::{model::prelude::*, prelude::*};

use super::storage;

pub async fn execute(ctx: &Context, msg: &Message, args: &[&str]) {
    let user_id = msg.author.id.get();
    let mut user_data = storage::load_user(user_id);

    let amount = if args.first().is_some_and(|s| s.eq_ignore_ascii_case("all")) {
        user_data.bank
    } else {
        match args.first().and_then(|s| s.parse::<u64>().ok()) {
            Some(value) if value > 0 => value,
            _ => {
                let _ = msg.reply(&ctx.http, "Usage: `!withdraw <amount|all>`").await;
                return;
            }
        }
    };

    if amount <= 0 || amount > user_data.bank {
        let _ = msg.reply(&ctx.http, "You don't have enough money in your bank.").await;
        return;
    }

    user_data.bank -= amount;
    user_data.wallet += amount;

    storage::save_user(user_id, &user_data);

    let _ = msg.channel_id.say(
        &ctx.http,
        format!("💵 Withdrew **${}** from your bank. New wallet: ${}, New bank: ${}", amount, user_data.wallet, user_data.bank),
    ).await;
}