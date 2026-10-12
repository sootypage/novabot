
use serenity::{model::prelude::*, prelude::*};

use super::storage;

pub async fn execute(ctx: &Context, msg: &Message, args: &[&str]) {
    let Some(target) = msg.mentions.first() else {
        let _ = msg.reply(&ctx.http, "Usage: `!pay @user <amount>`").await;
        return;
    };

    let Some(amount) = args.iter().find_map(|arg| arg.parse::<u64>().ok()) else {
        let _ = msg.reply(&ctx.http, "Enter an amount, such as `!pay @user 25`.").await;
        return;
    };

    if amount <= 0 {
        let _ = msg.reply(&ctx.http, "The amount must be greater than zero.").await;
        return;
    }

    if target.bot || target.id == msg.author.id {
        let _ = msg.reply(&ctx.http, "You can't pay yourself or a bot.").await;
        return;
    }

    let sender_id = msg.author.id.get();
    let receiver_id = target.id.get();

    let mut sender_data = storage::load_user(sender_id);

    if sender_data.wallet < amount {
        let _ = msg.reply(&ctx.http, "You don't have enough money in your wallet.").await;
        return;
    }

    sender_data.wallet -= amount;
    storage::save_user(sender_id, &sender_data);

    let mut receiver_data = storage::load_user(receiver_id);
    receiver_data.wallet += amount;
    storage::save_user(receiver_id, &receiver_data);

    let _ = msg.channel_id.say(
        &ctx.http,
        format!("💸 {} paid **${}** to {}.", msg.author, amount, target),
    ).await;
}
