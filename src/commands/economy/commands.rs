use super::engine::{self, *};
use anyhow::{ensure, Result};
use rand::Rng;
use serenity::all::*;

fn amount(text: &str, available: u64) -> Result<u64> {
    let value = match text.to_ascii_lowercase().as_str() {
        "all" => available,
        "half" => available / 2,
        _ => text.parse::<u64>()?,
    };
    ensure!(
        value > 0 && value <= MAX_COINS,
        "Enter a positive amount, all, or half (maximum one trillion)."
    );
    Ok(value)
}

fn reward(account: &mut Account, key: &str, cooldown: u64, coins: u64, now: i64) -> Result<()> {
    account.check_cooldown(key, cooldown, now)?;
    account.credit(coins)?;
    account.cooldowns.insert(key.into(), now);
    Ok(())
}

pub async fn execute(ctx: &Context, msg: &Message, command: &str, args: &[&str]) {
    let result = async {
        let guild = msg
            .guild_id
            .ok_or_else(|| anyhow::anyhow!("Economy commands are available in servers."))?;
        let mut target = msg.author.id;
        if matches!(
            command,
            "pay" | "give" | "steal" | "rob" | "balance" | "profile" | "inventory"
        ) {
            if let Some(value) = args.first() {
                target = UserId::new(crate::community::models::snowflake(value)?);
            }
            let member = guild.member(&ctx.http, target).await?;
            ensure!(!member.user.bot, "Choose a human member of this server.");
        }
        let now = chrono::Utc::now().timestamp();
        let response =
            engine::transaction(guild.get(), &[msg.author.id.get(), target.get()], |data| {
                ensure!(
                    data.settings.enabled,
                    "The economy is disabled on this server."
                );
                for id in [msg.author.id.to_string(), target.to_string()] {
                    data.accounts.get_mut(&id).unwrap().reset_quests(now);
                }
                run(data, msg.author.id.get(), target.get(), command, args, now)
            })?;
        crate::community::say(ctx, msg.channel_id, response).await?;
        Ok::<(), anyhow::Error>(())
    }
    .await;
    if let Err(error) = result {
        let _ = crate::community::say(ctx, msg.channel_id, format!("Economy: {}", error)).await;
    }
}

fn run(
    data: &mut Data,
    user: u64,
    target: u64,
    command: &str,
    args: &[&str],
    now: i64,
) -> Result<String> {
    let settings = data.settings.clone();
    settings.validate()?;
    let id = user.to_string();
    let mut account = data.accounts[&id].clone();
    let mut rng = rand::thread_rng();
    let response = match command {
        "balance" => {
            let other = &data.accounts[&target.to_string()];
            format!("<@{}>'s balance\nWallet: **{}**\nBank: **{}**\nTotal: **{}**", target, settings.money(other.wallet), settings.money(other.bank), settings.money(other.wallet.saturating_add(other.bank)))
        }
        "daily" => {
            account.check_cooldown("daily", 86400, now)?;
            let previous = account.cooldowns.get("daily").copied();
            account.daily_streak = if previous.is_some_and(|last| now.saturating_sub(last) < 172800) { account.daily_streak.saturating_add(1) } else { 1 };
            let coins = settings.daily_reward + settings.streak_bonus * account.daily_streak.saturating_sub(1).min(6);
            reward(&mut account, "daily", 86400, coins, now)?;
            format!("Daily reward: **{}**. Streak: **{} days**. Wallet: {}", settings.money(coins), account.daily_streak, settings.money(account.wallet))
        }
        "weekly" | "monthly" => {
            let (cooldown, coins) = if command == "weekly" { (7 * 86400, settings.weekly_reward) } else { (30 * 86400, settings.monthly_reward) };
            reward(&mut account, command, cooldown, coins, now)?;
            format!("{} reward claimed: **{}**. Wallet: {}", command, settings.money(coins), settings.money(account.wallet))
        }
        "jobs" => "Available jobs: **builder**, **chef**, **developer**. Choose with `!job <name>`. Work experience increases payouts by 5% every 10 shifts, up to 100%. Changing jobs does not reset cooldowns or experience.".into(),
        "job" => {
            ensure!(args.len() == 1 && matches!(args[0], "builder" | "chef" | "developer"), "Usage: !job builder|chef|developer");
            account.job = args[0].into();
            format!("Your job is now **{}**. Earn coins with !work.", account.job)
        }
        "work" => {
            account.check_cooldown("work", settings.work_cooldown, now)?;
            let base = rng.gen_range(settings.work_min..=settings.work_max);
            let coins = base + base * ((account.work_count / 10) * 5).min(100) / 100;
            reward(&mut account, "work", settings.work_cooldown, coins, now)?;
            account.work_count = account.work_count.saturating_add(1);
            account.quest_work = account.quest_work.saturating_add(1);
            format!("You worked as a {} and earned **{}**. Shifts completed: {}. Wallet: {}", if account.job.is_empty() { "freelancer" } else { &account.job }, settings.money(coins), account.work_count, settings.money(account.wallet))
        }
        "fish" | "mine" | "hunt" => {
            let (tool, activity) = match command { "fish" => ("fishing_rod", "fishing"), "mine" => ("pickaxe", "mining"), _ => ("hunting_bow", "hunting") };
            let bonus = if account.inventory.get(tool).copied().unwrap_or(0) > 0 { 2 } else { 1 };
            let coins = rng.gen_range(30..=150) * bonus;
            reward(&mut account, command, settings.activity_cooldown, coins, now)?;
            account.quest_gather = account.quest_gather.saturating_add(1);
            format!("You went {} and earned **{}**. {}", activity, settings.money(coins), if bonus == 2 { "Your tool doubled the reward!" } else { "Buy a tool in !shop to double future rewards." })
        }
        "deposit" | "withdraw" => {
            ensure!(args.len() == 1, "Usage: !deposit <amount|all|half> or !withdraw <amount|all|half>");
            let (from, to) = if command == "deposit" { (&mut account.wallet, &mut account.bank) } else { (&mut account.bank, &mut account.wallet) };
            let coins = amount(args[0], *from)?;
            ensure!(coins <= *from && to.checked_add(coins).is_some_and(|n| n <= MAX_COINS), "Insufficient funds or destination balance limit reached.");
            *from -= coins; *to += coins;
            format!("{} completed: {}. Wallet: {}; bank: {}", command, settings.money(coins), settings.money(account.wallet), settings.money(account.bank))
        }
        "pay" | "give" => {
            ensure!(args.len() == 2, "Usage: !pay @member <amount|all|half>");
            let coins = amount(args[1], account.wallet)?;
            engine::transfer(data, user, target, coins)?;
            engine::record(data, user, format!("Paid {} coins to {}", coins, target));
            return Ok(format!("Paid **{}** to <@{}>.", settings.money(coins), target));
        }
        "shop" => {
            let page = args.first().copied().unwrap_or("1").parse::<usize>()?;
            ensure!((1..=100).contains(&page), "Choose a shop page between 1 and 100.");
            let items: Vec<_> = data.shop.iter().filter(|(_, item)| item.enabled).collect();
            ensure!(!items.is_empty(), "The server shop is empty.");
            let lines = items.iter().skip((page - 1) * 5).take(5).map(|(id, item)| format!("**{}** (`{}`) — {}\n{}", item.name, id, settings.money(item.price), item.description.chars().take(100).collect::<String>())).collect::<Vec<_>>();
            ensure!(!lines.is_empty(), "That shop page is empty.");
            format!("**Server shop — page {}/{}**\n{}\nBuy: `!buy <item_id> [quantity]`. Resale: {}% with `!sell`.", page, items.len().div_ceil(5), lines.join("\n\n"), settings.sell_percent)
        }
        "buy" => {
            ensure!((1..=2).contains(&args.len()), "Usage: !buy <item_id> [quantity]");
            let quantity = args.get(1).copied().unwrap_or("1").parse::<u64>()?;
            let coins = engine::buy(data, user, args[0], quantity)?;
            engine::record(data, user, format!("Bought {} of {} for {} coins", quantity, args[0], coins));
            return Ok(format!("Bought {} × `{}` for {}. Use !inventory to see your items.", quantity, args[0], settings.money(coins)));
        }
        "sell" => {
            ensure!((1..=2).contains(&args.len()), "Usage: !sell <item_id> [quantity|all]");
            ensure!(settings.sell_percent > 0, "Selling is disabled on this server.");
            let item = data.shop.get(args[0]).ok_or_else(|| anyhow::anyhow!("That item is no longer listed; ask a manager to restore it before selling."))?;
            let owned = account.inventory.get(args[0]).copied().unwrap_or(0);
            let quantity = amount(args.get(1).copied().unwrap_or("1"), owned)?;
            ensure!(quantity <= owned, "You do not own enough of this item.");
            let coins = (item.price * settings.sell_percent / 100).checked_mul(quantity).ok_or_else(|| anyhow::anyhow!("Sale is too large."))?;
            ensure!(coins > 0, "Resale value rounds to zero for this item.");
            account.credit(coins)?;
            if owned == quantity { account.inventory.remove(args[0]); } else { account.inventory.insert(args[0].into(), owned - quantity); }
            format!("Sold {} × `{}` for {}.", quantity, args[0], settings.money(coins))
        }
        "inventory" => {
            let other = &data.accounts[&target.to_string()];
            let lines = other.inventory.iter().filter(|(_, count)| **count > 0).take(15).map(|(item, count)| format!("`{}` × {}", item, count)).collect::<Vec<_>>();
            format!("**Inventory for <@{}>**\n{}", target, if lines.is_empty() { "No items yet. Visit !shop.".into() } else { lines.join("\n") })
        }
        "profile" => {
            let other = &data.accounts[&target.to_string()];
            format!("**Economy profile: <@{}>**\nWallet: {} | Bank: {}\nJob: {} | Work shifts: {}\nDaily streak: {} days\nRewards earned: {} | Purchases/fines/bets spent: {}\nInventory: {} types", target, settings.money(other.wallet), settings.money(other.bank), if other.job.is_empty() { "freelancer" } else { &other.job }, other.work_count, other.daily_streak, settings.money(other.earned), settings.money(other.spent), other.inventory.values().filter(|&&n| n > 0).count())
        }
        "leaderboard" => {
            let mut rows: Vec<_> = data.accounts.iter().collect();
            rows.sort_by_key(|(id, a)| (std::cmp::Reverse(a.wallet.saturating_add(a.bank)), *id));
            format!("**Server wealth leaderboard**\n{}", rows.iter().take(10).enumerate().map(|(i, (id, a))| format!("{}. <@{}> — {}", i + 1, id, settings.money(a.wallet.saturating_add(a.bank)))).collect::<Vec<_>>().join("\n"))
        }
        "crime" => {
            ensure!(settings.robbery_enabled, "Crime and robbery are disabled by this server.");
            account.check_cooldown("crime", 3600, now)?;
            account.cooldowns.insert("crime".into(), now);
            if rng.gen_bool(0.45) { let coins = rng.gen_range(200..=800); account.credit(coins)?; format!("Your fictional heist succeeded: +{}.", settings.money(coins)) }
            else { let fine = rng.gen_range(100..=300).min(account.wallet); account.debit(fine)?; format!("Your heist failed. Fine: {}. Bank savings were untouched.", settings.money(fine)) }
        }
        "steal" | "rob" => {
            ensure!(settings.robbery_enabled, "Crime and robbery are disabled by this server.");
            ensure!(target != user && args.len() == 1, "Usage: !rob @other_member");
            account.check_cooldown("rob", 3600, now)?;
            let mut victim = data.accounts[&target.to_string()].clone();
            ensure!(victim.wallet >= 100, "That member needs at least 100 coins in their wallet.");
            victim.check_cooldown("robbed", 3600, now)?;
            account.cooldowns.insert("rob".into(), now);
            victim.cooldowns.insert("robbed".into(), now);
            let outcome = if victim.inventory.get("padlock").copied().unwrap_or(0) > 0 {
                *victim.inventory.get_mut("padlock").unwrap() -= 1;
                "Their wallet padlock blocked the robbery and was consumed.".to_string()
            } else if rng.gen_bool(0.3) {
                let coins = (victim.wallet / 5).min(500).max(1);
                ensure!(account.wallet.checked_add(coins).is_some_and(|n| n <= MAX_COINS), "Your wallet limit has been reached.");
                victim.wallet -= coins; account.wallet += coins;
                format!("You stole {} from <@{}>. Their bank was untouched.", settings.money(coins), target)
            } else {
                let fine = account.wallet.min(200); account.debit(fine)?;
                format!("Robbery failed. Fine: {}.", settings.money(fine))
            };
            data.accounts.insert(target.to_string(), victim);
            outcome
        }
        "gamble" | "coinflip" | "slots" => {
            ensure!(settings.gambling_enabled, "Games with wagers are disabled on this server.");
            account.check_cooldown("games", 3, now)?;
            let input = if command == "coinflip" {
                ensure!(args.len() == 2 && matches!(args[0], "heads" | "tails"), "Usage: !coinflip heads|tails <amount>"); args[1]
            } else { ensure!(args.len() == 1, "Usage: !gamble <amount> or !slots <amount>"); args[0] };
            let bet = amount(input, account.wallet)?;
            ensure!(bet <= settings.max_bet && bet <= account.wallet, "Bet exceeds your wallet or the server's maximum bet.");
            let maximum_payout = bet * if command == "slots" { 5 } else { 2 };
            ensure!((account.wallet - bet).checked_add(maximum_payout).is_some_and(|n| n <= MAX_COINS), "Your wallet needs room for a winning payout. Deposit coins before wagering.");
            let (multiplier, display) = if command == "slots" {
                let reels: [u8; 3] = std::array::from_fn(|_| rng.gen_range(0..6));
                let payout = if reels[0] == reels[1] && reels[1] == reels[2] { 5 } else if reels[0] == reels[1] || reels[1] == reels[2] || reels[0] == reels[2] { 2 } else { 0 };
                (payout, format!("Slots: {} | {} | {}", reels[0] + 1, reels[1] + 1, reels[2] + 1))
            } else {
                let result = if rng.gen_bool(0.5) { "heads" } else { "tails" };
                let choice = if command == "coinflip" { args[0] } else { "heads" };
                (if result == choice { 2 } else { 0 }, format!("Coin landed on {}", result))
            };
            account.debit(bet)?;
            let payout = bet * multiplier;
            account.credit(payout)?;
            account.cooldowns.insert("games".into(), now);
            format!("{}. Bet: {}; payout: {} (includes stake). Wallet: {}", display, settings.money(bet), settings.money(payout), settings.money(account.wallet))
        }
        "quests" => {
            let quests = [("work", account.quest_work, 5, 500), ("gather", account.quest_gather, 5, 500), ("pay", account.quest_pay, 1, 250)];
            if args.first() == Some(&"claim") {
                let eligible: Vec<_> = quests.iter().filter(|(key, done, goal, _)| done >= goal && !account.quest_claimed.contains(&key.to_string())).collect();
                ensure!(!eligible.is_empty(), "No unclaimed completed quests. Use !quests to see progress.");
                let coins = eligible.iter().map(|q| q.3).sum();
                account.credit(coins)?;
                for quest in eligible { account.quest_claimed.push(quest.0.into()); }
                format!("Quest rewards claimed: {}.", settings.money(coins))
            } else {
                format!("**Daily quests (reset at midnight UTC)**\n{}\nUse `!quests claim` to collect completed rewards.", quests.iter().map(|(key, done, goal, coins)| format!("{}: {}/{} — {} {}", key, done.min(goal), goal, settings.money(*coins), if account.quest_claimed.contains(&key.to_string()) { "(claimed)" } else { "" })).collect::<Vec<_>>().join("\n"))
            }
        }
        "cooldowns" => {
            let list = [("daily",86400), ("weekly",604800), ("monthly",2592000), ("work",settings.work_cooldown), ("fish",settings.activity_cooldown), ("mine",settings.activity_cooldown), ("hunt",settings.activity_cooldown), ("crime",3600), ("rob",3600), ("games",3)];
            format!("**Your cooldowns**\n{}", list.iter().map(|(key, seconds)| {
                let remaining = account.cooldowns.get(*key).map(|last| last.saturating_add(*seconds as i64).saturating_sub(now).max(0)).unwrap_or(0);
                format!("{}: {}", key, if remaining == 0 { "ready".into() } else { format!("{}s", remaining) })
            }).collect::<Vec<_>>().join("\n"))
        }
        _ => anyhow::bail!("Unknown economy command. Use !help economy."),
    };
    data.accounts.insert(id, account);
    if !matches!(
        command,
        "balance"
            | "profile"
            | "inventory"
            | "shop"
            | "jobs"
            | "leaderboard"
            | "cooldowns"
            | "quests"
    ) || (command == "quests" && args.first() == Some(&"claim"))
    {
        engine::record(data, user, format!("Used {}", command));
    }
    Ok(response)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn fixture() -> Data {
        let mut data = Data::default();
        data.accounts.insert("1".into(), Account::default());
        data
    }
    #[test]
    fn purchases_resales_and_full_wallet_wagers_are_consistent() {
        let mut data = fixture();
        data.accounts.get_mut("1").unwrap().wallet = 1000;
        run(&mut data, 1, 1, "buy", &["fishing_rod"], 100000).unwrap();
        assert_eq!(data.accounts["1"].wallet, 500);
        run(&mut data, 1, 1, "sell", &["fishing_rod", "all"], 100000).unwrap();
        assert_eq!(data.accounts["1"].wallet, 750);
        assert!(!data.accounts["1"].inventory.contains_key("fishing_rod"));
        assert_eq!(data.history.len(), 2);
        data.accounts.get_mut("1").unwrap().wallet = MAX_COINS;
        assert!(run(&mut data, 1, 1, "gamble", &["1"], 100000).is_err());
        assert_eq!(data.accounts["1"].wallet, MAX_COINS);
        assert!(!data.accounts["1"].cooldowns.contains_key("games"));
    }

    #[test]
    fn daily_cooldown_and_streak_cannot_be_double_claimed() {
        let mut data = fixture();
        run(&mut data, 1, 1, "daily", &[], 100000).unwrap();
        assert!(run(&mut data, 1, 1, "daily", &[], 100001).is_err());
        run(&mut data, 1, 1, "daily", &[], 186400).unwrap();
        assert_eq!(data.accounts["1"].daily_streak, 2);
        assert_eq!(data.accounts["1"].wallet, 2100);
    }
    #[test]
    fn banking_conserves_funds_and_quest_rewards_cannot_repeat() {
        let mut data = fixture();
        data.accounts.get_mut("1").unwrap().wallet = 100;
        run(&mut data, 1, 1, "deposit", &["all"], 100000).unwrap();
        assert_eq!(data.accounts["1"].bank, 100);
        run(&mut data, 1, 1, "withdraw", &["half"], 100000).unwrap();
        assert_eq!(data.accounts["1"].wallet, 50);
        data.accounts.get_mut("1").unwrap().quest_work = 5;
        run(&mut data, 1, 1, "quests", &["claim"], 100000).unwrap();
        assert!(run(&mut data, 1, 1, "quests", &["claim"], 100000).is_err());
        assert_eq!(data.accounts["1"].wallet, 550);
    }
}
