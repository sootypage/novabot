use serenity::prelude::*;
use serenity::model::channel::Message;

use crate::commands::economy::storage;

pub async fn execute(ctx: &Context, msg: &Message, args: &[&str]) {
    if args.is_empty() {
        let _ = msg
            .channel_id
            .say(&ctx.http, "Usage: `!steal @user`")
            .await;
        return;
    }

    let user_id = msg.author.id.get();
    let mut user_data = storage::load_user(user_id);

    // Check cooldown (30 minutes)
    if let Some(last_stolen) = user_data.last_stolen {
        let elapsed = chrono::Utc::now().timestamp() - last_stolen;
        if elapsed < 1800 {
            let remaining = 1800 - elapsed;
            let minutes = remaining / 60;
            let _ = msg
                .channel_id
                .say(
                    &ctx.http,
                    format!("⏰ You must wait {} minutes before stealing again.", minutes),
                )
                .await;
            return;
        }
    }

    // Parse the user mention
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
            .say(&ctx.http, "You cannot steal from yourself.")
            .await;
        return;
    }

    let mut target_data = storage::load_user(target_user_id);

    if target_data.wallet < 100 {
        let _ = msg
            .channel_id
            .say(&ctx.http, "That user doesn't have enough coins to steal from.")
            .await;
        return;
    }

    // 30% chance to succeed
    if rand::random::<f64>() < 0.3 {
        // Success - steal 10-25% of target's wallet
        let steal_percentage = (rand::random::<f64>() * 0.15) + 0.10;
        let stolen_amount = (target_data.wallet as f64 * steal_percentage) as u64;

        target_data.wallet -= stolen_amount;
        user_data.wallet += stolen_amount;

        user_data.last_stolen = Some(chrono::Utc::now().timestamp());

        storage::save_user(user_id, &user_data);
        storage::save_user(target_user_id, &target_data);

        let _ = msg
            .channel_id
            .say(
                &ctx.http,
                format!("🎭 You stole {} coins from <@{}>! Your new balance: {}", stolen_amount, target_user_id, user_data.wallet),
            )
            .await;
    } else {
        // Failed - lose 10 coins
        user_data.last_stolen = Some(chrono::Utc::now().timestamp());

        if user_data.wallet >= 10 {
            user_data.wallet -= 10;
        }

        storage::save_user(user_id, &user_data);

        let _ = msg
            .channel_id
            .say(
                &ctx.http,
                format!("🚨 You got caught stealing and lost 10 coins! Your new balance: {}", user_data.wallet),
            )
            .await;
    }
}
