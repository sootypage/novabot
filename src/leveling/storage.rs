use crate::storage;
use anyhow::{ensure, Result};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct UserLevelData {
    pub xp: u64,
    pub level: u64,
    pub messages: u64,
    pub last_xp_gain: Option<i64>,
    pub awarded_roles: BTreeSet<u64>,
    pub reward_revision: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub enabled: bool,
    pub xp_min: u64,
    pub xp_max: u64,
    pub cooldown_seconds: u64,
    pub announcements: bool,
    pub announcement_channel: Option<u64>,
    pub stack_rewards: bool,
    pub rewards: BTreeMap<u64, u64>,
    pub revision: u64,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            enabled: true,
            xp_min: 10,
            xp_max: 25,
            cooldown_seconds: 60,
            announcements: true,
            announcement_channel: None,
            stack_rewards: true,
            rewards: BTreeMap::new(),
            revision: 1,
        }
    }
}

impl Settings {
    pub fn validate(&self) -> Result<()> {
        ensure!(
            self.xp_min <= self.xp_max && self.xp_max <= 1000,
            "XP range must be 0-1000, with minimum <= maximum."
        );
        ensure!(
            (15..=3600).contains(&self.cooldown_seconds),
            "XP cooldown must be 15-3600 seconds."
        );
        ensure!(
            self.rewards.len() <= 50
                && self
                    .rewards
                    .iter()
                    .all(|(&level, &role)| (1..=10000).contains(&level) && role > 0),
            "Configure up to 50 reward levels (1-10000) with valid roles."
        );
        let unique: BTreeSet<_> = self.rewards.values().collect();
        ensure!(
            unique.len() == self.rewards.len(),
            "Use a different role for each reward level."
        );
        Ok(())
    }
    pub fn desired_roles(&self, level: u64) -> BTreeSet<u64> {
        if self.stack_rewards {
            self.rewards
                .range(..=level)
                .map(|(_, &role)| role)
                .collect()
        } else {
            self.rewards
                .range(..=level)
                .next_back()
                .map(|(_, &role)| role)
                .into_iter()
                .collect()
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct Data {
    pub settings: Settings,
    pub users: BTreeMap<String, UserLevelData>,
}

const FILE: &str = "leveling_v2.json";
fn load_unlocked(guild: u64) -> Result<Data> {
    Ok(storage::load_json(guild, FILE)?.unwrap_or_default())
}
pub fn read(guild: u64) -> Result<Data> {
    let _guard = storage::transaction_lock()?;
    load_unlocked(guild)
}
pub fn transaction<T>(
    guild: u64,
    user: Option<u64>,
    operation: impl FnOnce(&mut Data) -> Result<T>,
) -> Result<T> {
    let _guard = storage::transaction_lock()?;
    let mut data = load_unlocked(guild)?;
    if let Some(user) = user {
        if !data.users.contains_key(&user.to_string()) {
            let mut legacy: UserLevelData =
                storage::load_json(user, "leveling.json")?.unwrap_or_default();
            legacy.level = level_from_xp(legacy.xp);
            data.users.insert(user.to_string(), legacy);
        }
    }
    let result = operation(&mut data)?;
    storage::save_json_atomic(guild, FILE, &data)?;
    Ok(result)
}

pub fn xp_for_level(level: u64) -> u64 {
    100u64.saturating_mul(level.saturating_mul(level))
}
pub fn level_from_xp(xp: u64) -> u64 {
    (xp / 100).isqrt()
}
pub fn xp_to_next_level(xp: u64) -> u64 {
    xp_for_level(level_from_xp(xp).saturating_add(1)).saturating_sub(xp)
}
pub fn progress(xp: u64) -> u64 {
    let level = level_from_xp(xp);
    let start = xp_for_level(level);
    let next = xp_for_level(level + 1);
    let span = next.saturating_sub(start);
    if span == 0 {
        100
    } else {
        (((xp.saturating_sub(start) as u128) * 100) / span as u128).min(100) as u64
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn legacy_xp_is_preserved_and_future_progress_is_server_specific() {
        let ids = storage::TestStores::new(3);
        let (first, second, user) = (ids.0[0], ids.0[1], ids.0[2]);
        let old = UserLevelData {
            xp: 250,
            messages: 12,
            last_xp_gain: Some(50),
            ..Default::default()
        };
        storage::save_json_atomic(user, "leveling.json", &old).unwrap();
        transaction(first, Some(user), |data| {
            let member = data.users.get_mut(&user.to_string()).unwrap();
            assert_eq!(member.xp, 250);
            assert_eq!(member.messages, 12);
            member.xp = 400;
            Ok(())
        })
        .unwrap();
        transaction(second, Some(user), |_| Ok(())).unwrap();
        assert_eq!(read(first).unwrap().users[&user.to_string()].xp, 400);
        assert_eq!(read(second).unwrap().users[&user.to_string()].xp, 250);
        assert_eq!(
            storage::load_json::<UserLevelData>(user, "leveling.json")
                .unwrap()
                .unwrap()
                .xp,
            250
        );
        let result: Result<()> = transaction(first, None, |data| {
            data.settings.rewards.insert(0, 123);
            data.settings.validate()
        });
        assert!(result.is_err());
        assert!(read(first).unwrap().settings.rewards.is_empty());
    }
    #[test]
    fn progress_is_bounded_and_uses_the_entire_level_span() {
        assert_eq!(level_from_xp(100), 1);
        assert_eq!(level_from_xp(399), 1);
        assert_eq!(progress(250), 50);
        assert_eq!(progress(399), 99);
        assert!(progress(u64::MAX) <= 100);
        assert_eq!(xp_to_next_level(250), 150);
    }
    #[test]
    fn cumulative_and_highest_only_rewards_respect_thresholds() {
        let mut settings = Settings::default();
        settings.rewards = [(1, 10), (5, 20), (10, 30)].into_iter().collect();
        assert!(settings.desired_roles(0).is_empty());
        assert_eq!(settings.desired_roles(5), [10, 20].into_iter().collect());
        settings.stack_rewards = false;
        assert_eq!(settings.desired_roles(9), [20].into_iter().collect());
        settings.rewards.insert(6, 20);
        assert!(settings.validate().is_err());
    }
}
