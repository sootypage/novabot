use rand::Rng;
use serenity::{model::prelude::*, prelude::*};

use super::storage;

const COOLDOWN: i64 = 60;

pub async fn execute(ctx: &Context, msg: &Message, _args: &[&str]) {
    let now = chrono::Utc::now().timestamp();
    let user_id = msg.author.id.get();
    let mut user_data = storage::load_user(user_id);

    if let Some(last_work) = user_data.last_work {
        if now < last_work.saturating_add(COOLDOWN) {
            let _ = msg.reply(
                &ctx.http,
                format!("⏰ Try working again in **{} seconds**.", last_work + COOLDOWN - now),
            ).await;
            return;
        }
    }

    let reward: u64 = rand::thread_rng().gen_range(50..=200);
    user_data.wallet += reward;
    user_data.last_work = Some(now);

    storage::save_user(user_id, &user_data);

    let _ = msg.channel_id.say(
        &ctx.http,
        format!("🛠️ {} earned **${}** for working! New balance: ${}", msg.author, reward, user_data.wallet),
    ).await;
}