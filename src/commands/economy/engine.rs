use crate::storage;
use anyhow::{ensure, Result};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashMap};

pub const MAX_COINS: u64 = 1_000_000_000_000;
const FILE: &str = "economy_v2.json";

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub enabled: bool,
    pub currency_name: String,
    pub currency_symbol: String,
    pub daily_reward: u64,
    pub streak_bonus: u64,
    pub weekly_reward: u64,
    pub monthly_reward: u64,
    pub work_min: u64,
    pub work_max: u64,
    pub work_cooldown: u64,
    pub activity_cooldown: u64,
    pub gambling_enabled: bool,
    pub robbery_enabled: bool,
    pub max_bet: u64,
    pub sell_percent: u64,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            enabled: true,
            currency_name: "coins".into(),
            currency_symbol: "🪙".into(),
            daily_reward: 1000,
            streak_bonus: 100,
            weekly_reward: 5000,
            monthly_reward: 25000,
            work_min: 50,
            work_max: 200,
            work_cooldown: 60,
            activity_cooldown: 120,
            gambling_enabled: true,
            robbery_enabled: false,
            max_bet: 10000,
            sell_percent: 50,
        }
    }
}

impl Settings {
    pub fn validate(&self) -> Result<()> {
        ensure!(
            !self.currency_name.trim().is_empty() && self.currency_name.chars().count() <= 32,
            "Currency name must be 1-32 characters."
        );
        ensure!(
            !self.currency_symbol.trim().is_empty() && self.currency_symbol.chars().count() <= 8,
            "Currency symbol must be 1-8 characters."
        );
        ensure!(
            self.work_min <= self.work_max && self.work_max <= 1_000_000,
            "Work rewards must be between 0 and 1,000,000, with minimum <= maximum."
        );
        ensure!(
            [
                self.daily_reward,
                self.streak_bonus,
                self.weekly_reward,
                self.monthly_reward
            ]
            .into_iter()
            .all(|n| n <= 1_000_000_000),
            "Rewards must not exceed one billion coins."
        );
        ensure!(
            (10..=86400).contains(&self.work_cooldown)
                && (10..=86400).contains(&self.activity_cooldown),
            "Cooldowns must be 10-86400 seconds."
        );
        ensure!(
            (1..=1_000_000_000).contains(&self.max_bet) && self.sell_percent <= 100,
            "Maximum bet must be 1-1,000,000,000 and resale percentage 0-100."
        );
        Ok(())
    }
    pub fn money(&self, amount: u64) -> String {
        format!("{} {}", self.currency_symbol, amount)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct Account {
    pub wallet: u64,
    pub bank: u64,
    pub inventory: BTreeMap<String, u64>,
    pub cooldowns: HashMap<String, i64>,
    pub daily_streak: u64,
    pub job: String,
    pub work_count: u64,
    pub earned: u64,
    pub spent: u64,
    pub quest_day: i64,
    pub quest_work: u64,
    pub quest_gather: u64,
    pub quest_pay: u64,
    pub quest_claimed: Vec<String>,
}

impl Account {
    pub fn credit(&mut self, amount: u64) -> Result<()> {
        ensure!(
            self.wallet
                .checked_add(amount)
                .is_some_and(|n| n <= MAX_COINS),
            "Wallet limit reached (one trillion coins)."
        );
        self.wallet += amount;
        self.earned = self.earned.saturating_add(amount);
        Ok(())
    }
    pub fn debit(&mut self, amount: u64) -> Result<()> {
        ensure!(
            amount <= self.wallet,
            "You do not have enough money in your wallet."
        );
        self.wallet -= amount;
        self.spent = self.spent.saturating_add(amount);
        Ok(())
    }
    pub fn check_cooldown(&self, key: &str, seconds: u64, now: i64) -> Result<()> {
        if let Some(last) = self.cooldowns.get(key) {
            let remaining = last.saturating_add(seconds as i64).saturating_sub(now);
            ensure!(
                remaining <= 0,
                "{} is available again in {} seconds.",
                key,
                remaining
            );
        }
        Ok(())
    }
    pub fn reset_quests(&mut self, now: i64) {
        let day = now.div_euclid(86400);
        if self.quest_day != day {
            self.quest_day = day;
            self.quest_work = 0;
            self.quest_gather = 0;
            self.quest_pay = 0;
            self.quest_claimed.clear();
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ShopItem {
    pub name: String,
    pub description: String,
    pub price: u64,
    pub enabled: bool,
}

impl ShopItem {
    pub fn validate(&self, id: &str) -> Result<()> {
        ensure!(
            !id.is_empty()
                && id.len() <= 32
                && id
                    .bytes()
                    .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == b'_'),
            "Item ID must be 1-32 lowercase letters, digits or underscores."
        );
        ensure!(
            !self.name.trim().is_empty()
                && self.name.chars().count() <= 80
                && self.description.chars().count() <= 250,
            "Item name must be 1-80 characters and description at most 250."
        );
        ensure!(
            (1..=1_000_000_000).contains(&self.price),
            "Item price must be 1-1,000,000,000."
        );
        Ok(())
    }
}

fn default_shop() -> BTreeMap<String, ShopItem> {
    [
        (
            "fishing_rod",
            "Fishing rod",
            "Doubles rewards from !fish.",
            500,
        ),
        ("pickaxe", "Pickaxe", "Doubles rewards from !mine.", 750),
        (
            "hunting_bow",
            "Hunting bow",
            "Doubles rewards from !hunt.",
            1000,
        ),
        (
            "padlock",
            "Wallet padlock",
            "Consumed to block one attempted robbery.",
            300,
        ),
    ]
    .into_iter()
    .map(|(id, name, description, price)| {
        (
            id.into(),
            ShopItem {
                name: name.into(),
                description: description.into(),
                price,
                enabled: true,
            },
        )
    })
    .collect()
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Entry {
    pub at: i64,
    pub actor: u64,
    pub action: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Data {
    pub settings: Settings,
    pub accounts: BTreeMap<String, Account>,
    pub shop: BTreeMap<String, ShopItem>,
    pub history: Vec<Entry>,
}

impl Default for Data {
    fn default() -> Self {
        Self {
            settings: Settings::default(),
            accounts: BTreeMap::new(),
            shop: default_shop(),
            history: vec![],
        }
    }
}

fn load_unlocked(guild: u64) -> Result<Data> {
    if let Some(data) = storage::load_json::<Data>(guild, FILE)? {
        return Ok(data);
    }
    let mut data = Data::default();
    if let Some(old) = storage::load_json::<super::storage::EconomyData>(guild, "economy.json")? {
        for id in old.wallets.keys().chain(old.banks.keys()) {
            let account = data.accounts.entry(id.clone()).or_default();
            account.wallet = old.wallets.get(id).copied().unwrap_or(0).max(0) as u64;
            account.bank = old.banks.get(id).copied().unwrap_or(0).max(0) as u64;
            if let Some(&last) = old.daily_claims.get(id) {
                account.cooldowns.insert("daily".into(), last);
            }
            if let Some(&last) = old.work_claims.get(id) {
                account.cooldowns.insert("work".into(), last);
            }
        }
    }
    // Legacy commands used global user files while the old leaderboard used
    // guild maps. Prefer the command balances when both versions exist.
    for (id, account) in &mut data.accounts {
        if let Ok(user) = id.parse::<u64>() {
            if let Some(legacy) = legacy_account(user)? {
                *account = legacy;
            }
        }
    }
    Ok(data)
}

fn legacy_account(user: u64) -> Result<Option<Account>> {
    let Some(legacy) = storage::load_json::<super::storage::UserData>(user, "user_economy.json")?
    else {
        return Ok(None);
    };
    let mut account = Account {
        wallet: legacy.wallet,
        bank: legacy.bank,
        inventory: legacy.inventory.into_iter().collect(),
        ..Default::default()
    };
    for (key, last) in [
        ("daily", legacy.last_daily),
        ("work", legacy.last_work),
        ("rob", legacy.last_stolen),
    ] {
        if let Some(last) = last {
            account.cooldowns.insert(key.into(), last);
        }
    }
    Ok(Some(account))
}

fn import_user(data: &mut Data, user: u64) -> Result<()> {
    let id = user.to_string();
    if data.accounts.contains_key(&id) {
        return Ok(());
    }
    data.accounts
        .insert(id, legacy_account(user)?.unwrap_or_default());
    Ok(())
}

pub fn read(guild: u64) -> Result<Data> {
    let _guard = storage::transaction_lock()?;
    load_unlocked(guild)
}

pub fn transaction<T>(
    guild: u64,
    users: &[u64],
    operation: impl FnOnce(&mut Data) -> Result<T>,
) -> Result<T> {
    let _guard = storage::transaction_lock()?;
    let mut data = load_unlocked(guild)?;
    for &user in users {
        import_user(&mut data, user)?;
    }
    let result = operation(&mut data)?;
    storage::save_json_atomic(guild, FILE, &data)?;
    Ok(result)
}

pub fn record(data: &mut Data, actor: u64, action: String) {
    data.history.push(Entry {
        at: chrono::Utc::now().timestamp(),
        actor,
        action,
    });
    if data.history.len() > 100 {
        data.history.drain(..data.history.len() - 100);
    }
}

pub fn transfer(data: &mut Data, sender: u64, receiver: u64, amount: u64) -> Result<()> {
    ensure!(
        sender != receiver && amount > 0,
        "Choose another member and an amount greater than zero."
    );
    let sender_id = sender.to_string();
    let receiver_id = receiver.to_string();
    ensure!(
        data.accounts[&sender_id].wallet >= amount,
        "You do not have enough money."
    );
    ensure!(
        data.accounts[&receiver_id]
            .wallet
            .checked_add(amount)
            .is_some_and(|n| n <= MAX_COINS),
        "The recipient's wallet limit has been reached."
    );
    data.accounts.get_mut(&sender_id).unwrap().wallet -= amount;
    data.accounts.get_mut(&receiver_id).unwrap().wallet += amount;
    data.accounts.get_mut(&sender_id).unwrap().quest_pay =
        data.accounts[&sender_id].quest_pay.saturating_add(1);
    Ok(())
}

pub fn buy(data: &mut Data, user: u64, id: &str, quantity: u64) -> Result<u64> {
    ensure!((1..=100).contains(&quantity), "Buy 1-100 items at a time.");
    let item = data
        .shop
        .get(id)
        .ok_or_else(|| anyhow::anyhow!("Item not found. Use !shop for item IDs."))?;
    ensure!(item.enabled, "This item is unavailable.");
    let price = item
        .price
        .checked_mul(quantity)
        .ok_or_else(|| anyhow::anyhow!("Price is too large."))?;
    let account = data.accounts.get_mut(&user.to_string()).unwrap();
    let owned = account.inventory.get(id).copied().unwrap_or(0);
    let next = owned
        .checked_add(quantity)
        .ok_or_else(|| anyhow::anyhow!("Inventory limit reached."))?;
    account.debit(price)?;
    account.inventory.insert(id.into(), next);
    Ok(price)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn legacy_import_is_once_per_server_and_never_overwrites_new_balances() {
        let ids = storage::TestStores::new(3);
        let (guild, second_guild, user) = (ids.0[0], ids.0[1], ids.0[2]);
        let legacy = super::super::storage::UserData {
            wallet: 700,
            bank: 300,
            last_daily: Some(123),
            ..Default::default()
        };
        storage::save_json_atomic(user, "user_economy.json", &legacy).unwrap();
        let mut old = super::super::storage::EconomyData::default();
        old.wallets.insert(user.to_string(), 10);
        storage::save_json_atomic(guild, "economy.json", &old).unwrap();
        transaction(guild, &[user], |data| {
            let account = data.accounts.get_mut(&user.to_string()).unwrap();
            assert_eq!((account.wallet, account.bank), (700, 300));
            assert_eq!(account.cooldowns["daily"], 123);
            account.wallet -= 100;
            Ok(())
        })
        .unwrap();
        transaction(second_guild, &[user], |_| Ok(())).unwrap();
        assert_eq!(read(guild).unwrap().accounts[&user.to_string()].wallet, 600);
        assert_eq!(
            read(second_guild).unwrap().accounts[&user.to_string()].wallet,
            700
        );
        transaction(guild, &[user], |_| Ok(())).unwrap();
        assert_eq!(read(guild).unwrap().accounts[&user.to_string()].wallet, 600);
        assert_eq!(
            storage::load_json::<super::super::storage::UserData>(user, "user_economy.json")
                .unwrap()
                .unwrap()
                .wallet,
            700
        );
    }

    #[test]
    fn concurrent_updates_do_not_lose_coins_and_failed_operations_do_not_commit() {
        let ids = storage::TestStores::new(2);
        let (guild, user) = (ids.0[0], ids.0[1]);
        let workers: Vec<_> = (0..6)
            .map(|_| {
                std::thread::spawn(move || {
                    for _ in 0..5 {
                        transaction(guild, &[user], |data| {
                            data.accounts.get_mut(&user.to_string()).unwrap().wallet += 1;
                            Ok(())
                        })
                        .unwrap();
                    }
                })
            })
            .collect();
        for worker in workers {
            worker.join().unwrap();
        }
        assert_eq!(read(guild).unwrap().accounts[&user.to_string()].wallet, 30);
        let result: Result<()> = transaction(guild, &[user], |data| {
            data.accounts.get_mut(&user.to_string()).unwrap().wallet = 999;
            anyhow::bail!("Rejected operation")
        });
        assert!(result.is_err());
        assert_eq!(read(guild).unwrap().accounts[&user.to_string()].wallet, 30);
        let path = storage::server_file(guild, FILE).unwrap();
        std::fs::write(&path, b"corrupt JSON").unwrap();
        assert!(transaction(guild, &[user], |_| Ok(())).is_err());
        assert_eq!(std::fs::read(path).unwrap(), b"corrupt JSON");
    }

    #[test]
    fn transfers_conserve_money_and_reject_overflow_without_debiting() {
        let mut data = Data::default();
        data.accounts.insert(
            "1".into(),
            Account {
                wallet: 100,
                ..Default::default()
            },
        );
        data.accounts.insert("2".into(), Account::default());
        transfer(&mut data, 1, 2, 25).unwrap();
        assert_eq!(data.accounts["1"].wallet + data.accounts["2"].wallet, 100);
        data.accounts.get_mut("2").unwrap().wallet = MAX_COINS;
        assert!(transfer(&mut data, 1, 2, 1).is_err());
        assert_eq!(data.accounts["1"].wallet, 75);
        assert!(transfer(&mut data, 1, 1, 1).is_err());
    }
    #[test]
    fn shop_checks_funds_and_persists_inventory() {
        let mut data = Data::default();
        data.accounts.insert(
            "1".into(),
            Account {
                wallet: 1000,
                ..Default::default()
            },
        );
        assert!(buy(&mut data, 1, "pickaxe", 2).is_err());
        assert_eq!(data.accounts["1"].wallet, 1000);
        buy(&mut data, 1, "pickaxe", 1).unwrap();
        let restored: Data = serde_json::from_str(&serde_json::to_string(&data).unwrap()).unwrap();
        assert_eq!(restored.accounts["1"].inventory["pickaxe"], 1);
        assert_eq!(restored.accounts["1"].wallet, 250);
    }
}
