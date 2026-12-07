use serenity::{model::prelude::*, prelude::*};

use super::storage;

const REWARD: u64 = 1000;
const COOLDOWN: i64 = 86_400;

pub async fn execute(ctx: &Context, msg: &Message, _args: &[&str]) {
    let now = chrono::Utc::now().timestamp();
    let user_id = msg.author.id.get();
    let mut user_data = storage::load_user(user_id);

    if let Some(last_claim) = user_data.last_daily {
        if now < last_claim.saturating_add(COOLDOWN) {
            let remaining = last_claim.saturating_add(COOLDOWN) - now;
            let hours = remaining / 3600;
            let minutes = (remaining % 3600) / 60;

            let _ = msg.reply(
                &ctx.http,
                format!("⏰ You can claim daily again in **{}h {}m**.", hours, minutes),
            ).await;
            return;
        }
    }

    user_data.daily_streak = match user_data.last_daily {
        Some(last) if now < last.saturating_add(2 * COOLDOWN) => user_data.daily_streak.max(1).saturating_add(1),
        _ => 1,
    };
    user_data.best_daily_streak = user_data.best_daily_streak.max(user_data.daily_streak);
    user_data.wallet = user_data.wallet.saturating_add(REWARD);
    user_data.last_daily = Some(now);

    storage::save_user(user_id, &user_data);

    let _ = msg.channel_id.say(
        &ctx.http,
        format!("🎁 {} claimed their daily reward of **${}**! New balance: ${}", msg.author, REWARD, user_data.wallet),
    ).await;
}
