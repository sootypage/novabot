use super::*;
use crate::{commands::economy::storage as coins, leveling::storage as levels};

struct Item {
    key: &'static str,
    name: &'static str,
    price: u64,
    level: u64,
    payout: Option<u64>,
}

const SHOP: &[Item] = &[
    Item {
        key: "pouch",
        name: "Coin pouch",
        price: 120,
        level: 0,
        payout: Some(100),
    },
    Item {
        key: "copper",
        name: "Copper badge",
        price: 200,
        level: 1,
        payout: None,
    },
    Item {
        key: "silver",
        name: "Silver badge",
        price: 600,
        level: 5,
        payout: None,
    },
    Item {
        key: "gold",
        name: "Gold badge",
        price: 1600,
        level: 10,
        payout: None,
    },
];

fn active_streak(data: &coins::UserData) -> u64 {
    if data
        .last_daily
        .is_some_and(|time| now() < time.saturating_add(2 * 86400))
    {
        data.daily_streak.max(1)
    } else {
        0
    }
}

fn achievements(data: &coins::UserData, progress: &levels::UserLevelData) -> Vec<&'static str> {
    let level = levels::level_from_xp(progress.xp);
    let mut earned = Vec::new();
    if data.last_daily.is_some() {
        earned.push("First daily");
    }
    if data.last_work.is_some() {
        earned.push("First shift");
    }
    if level >= 1 {
        earned.push("Level 1");
    }
    if level >= 5 {
        earned.push("Level 5");
    }
    if level >= 10 {
        earned.push("Level 10");
    }
    if data.best_daily_streak.max(active_streak(data)) >= 7 {
        earned.push("Seven-day streak");
    }
    if data.last_quest.is_some() {
        earned.push("Quest completed");
    }
    earned
}

pub(super) async fn execute(command: &Invocation<'_>, name: &str) -> Result<()> {
    if name == "shop" || name == "rewards" {
        let lines: Vec<_> = SHOP
            .iter()
            .map(|item| {
                if name == "shop" {
                    format!(
                        "**{}** · {} coins · Level {}\n{}",
                        item.key,
                        item.price,
                        item.level,
                        item.payout.map_or_else(
                            || format!("Equip the {} on your profile.", item.name),
                            |coins| format!("Open for {coins} coins.")
                        )
                    )
                } else {
                    format!("Level {} unlocks {} in the shop.", item.level, item.name)
                }
            })
            .collect();
        return command.reply(lines.join("\n")).await;
    }
    let target = if name == "profile" && !command.args.is_empty() {
        command.user_arg(0)?
    } else {
        command.user()
    };
    let id = target.get();
    let mut data = coins::load_user_checked(id)?;
    let response = match name {
        "profile" => {
            let progress = levels::load_user(id);
            let earned = achievements(&data, &progress);
            let badge = data
                .badge
                .as_ref()
                .and_then(|key| SHOP.iter().find(|item| item.key == key))
                .map_or("None", |item| item.name);
            format!("<@{target}>'s profile\nLevel {} · {} XP · {} XP-awarding messages\nEquipped badge: {badge}\nAchievements: {}",
                levels::level_from_xp(progress.xp), progress.xp, progress.messages,
                if earned.is_empty() { "None yet".into() } else { earned.join(", ") })
        }
        "achievements" => {
            let earned = achievements(&data, &levels::load_user(id));
            if earned.is_empty() {
                "You haven't unlocked any achievements yet.".into()
            } else {
                format!("**Your achievements**\n{}", earned.join("\n"))
            }
        }
        "streak" => format!(
            "Current daily streak: **{}** · Best: **{}**",
            active_streak(&data),
            data.best_daily_streak
                .max(u64::from(data.last_daily.is_some()))
        ),
        "inventory" => {
            let lines: Vec<_> = SHOP
                .iter()
                .filter_map(|item| {
                    data.inventory
                        .get(item.key)
                        .filter(|count| **count != 0)
                        .map(|count| format!("{} × {} ({})", count, item.key, item.name))
                })
                .collect();
            if lines.is_empty() {
                "Your inventory is empty. Use !shop to see available items.".into()
            } else {
                lines.join("\n")
            }
        }
        "quest" => {
            let today = now().div_euclid(86400);
            let today_claim =
                |value: Option<i64>| value.is_some_and(|value| value.div_euclid(86400) == today);
            let daily = today_claim(data.last_daily);
            let work = today_claim(data.last_work);
            if today_claim(data.last_quest) {
                "Today's quest reward has already been claimed.".into()
            } else if command.args.first() == Some(&"claim") {
                require(
                    daily && work,
                    "Complete !daily and !work today (UTC) before claiming.",
                )?;
                data.wallet = data
                    .wallet
                    .checked_add(250)
                    .ok_or_else(|| problem("Your wallet is full."))?;
                data.last_quest = Some(now());
                coins::save_user_checked(id, &data)?;
                "Daily quest complete. You earned **250 coins**.".into()
            } else {
                format!("**Daily quest (UTC)**\nClaim !daily: {}\nUse !work: {}\nThen use !quest claim for 250 coins.",
                    if daily { "Done" } else { "Pending" }, if work { "Done" } else { "Pending" })
            }
        }
        "buy" | "sell" | "use" => {
            let key = command.args.first().ok_or_else(|| {
                problem(format!("Usage: !{name} <item>. Use !shop for item names."))
            })?;
            let item = SHOP
                .iter()
                .find(|item| item.key.eq_ignore_ascii_case(key))
                .ok_or_else(|| problem("Unknown item. Use !shop for item names."))?;
            let owned = *data.inventory.get(item.key).unwrap_or(&0);
            let result = match name {
                "buy" => {
                    require(
                        levels::level_from_xp(levels::load_user(id).xp) >= item.level,
                        format!("You need level {} to buy this item.", item.level),
                    )?;
                    require(
                        data.wallet >= item.price,
                        "You don't have enough coins in your wallet.",
                    )?;
                    require(owned < 100, "Your inventory already has 100 of that item.")?;
                    data.wallet -= item.price;
                    data.inventory.insert(item.key.into(), owned + 1);
                    format!("Bought **{}** for **{} coins**.", item.name, item.price)
                }
                "sell" => {
                    require(owned > 0, "You don't own that item.")?;
                    remove_item(&mut data, item, owned);
                    let refund = item.price / 2;
                    data.wallet = data
                        .wallet
                        .checked_add(refund)
                        .ok_or_else(|| problem("Your wallet is full."))?;
                    format!("Sold **{}** for **{refund} coins**.", item.name)
                }
                _ => {
                    require(owned > 0, "You don't own that item.")?;
                    if let Some(payout) = item.payout {
                        remove_item(&mut data, item, owned);
                        data.wallet = data
                            .wallet
                            .checked_add(payout)
                            .ok_or_else(|| problem("Your wallet is full."))?;
                        format!("Opened **{}** for **{payout} coins**.", item.name)
                    } else {
                        data.badge = Some(item.key.into());
                        format!("Equipped **{}** on your profile.", item.name)
                    }
                }
            };
            coins::save_user_checked(id, &data)?;
            result
        }
        _ => unreachable!(),
    };
    command.reply(response).await
}

fn remove_item(data: &mut coins::UserData, item: &Item, owned: u64) {
    if owned > 1 {
        data.inventory.insert(item.key.into(), owned - 1);
    } else {
        data.inventory.remove(item.key);
        if data.badge.as_deref() == Some(item.key) {
            data.badge = None;
        }
    }
}
