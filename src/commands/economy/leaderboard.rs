use serenity::{model::prelude::*, prelude::*};

use super::storage;

pub async fn execute(ctx: &Context, msg: &Message, _args: &[&str]) {
    let Some(guild_id) = msg.guild_id else { return };
    let data = storage::load(guild_id.get());

    let mut balances: Vec<(u64, i64)> = data.wallets.iter()
        .filter_map(|(id, wallet)| {
            let user_id = id.parse::<u64>().ok()?;
            let bank = storage::bank(&data, user_id);
            Some((user_id, wallet.saturating_add(bank)))
        })
        .collect();

    balances.sort_by(|a, b| b.1.cmp(&a.1));
    balances.truncate(10);

    if balances.is_empty() {
        let _ = msg.reply(&ctx.http, "The economy leaderboard is empty.").await;
        return;
    }

    let mut output = String::from("🏆 **Economy Leaderboard**\n");

    for (index, (user_id, balance)) in balances.iter().enumerate() {
        output.push_str(&format!(
            "`{:>2}.` <@{}> — **${}**\n",
            index + 1,
            user_id,
            balance
        ));
    }

    let _ = msg.channel_id.say(&ctx.http, output).await;
}