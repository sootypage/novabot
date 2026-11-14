use anyhow::{ensure, Result};
use rand::seq::SliceRandom;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeSet, HashMap};

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct GuildState {
    pub ticket_config: Option<TicketConfig>,
    pub tickets: HashMap<u64, Ticket>,
    pub reaction_roles: Vec<ReactionRole>,
    pub polls: HashMap<u64, Poll>,
    pub giveaways: HashMap<u64, Giveaway>,
    pub channel_locks: HashMap<u64, ChannelLock>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TicketConfig {
    pub category_id: u64,
    pub support_role_id: u64,
    pub panels: BTreeSet<u64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Ticket {
    pub owner_id: u64,
    pub support_role_id: u64,
    pub control_message_id: u64,
    pub closed: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReactionRole {
    pub channel_id: u64,
    pub message_id: u64,
    pub emoji: String,
    pub role_id: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Poll {
    pub channel_id: u64,
    pub creator_id: u64,
    pub question: String,
    pub options: Vec<String>,
    pub votes: HashMap<u64, usize>,
    pub ends_at: i64,
    pub closed: bool,
    pub published: bool,
}

impl Poll {
    pub fn vote(&mut self, user: u64, option: usize, now: i64) -> Result<()> {
        ensure!(!self.closed && now < self.ends_at, "This poll has ended.");
        ensure!(option < self.options.len(), "Invalid poll option.");
        self.votes.insert(user, option);
        Ok(())
    }

    pub fn counts(&self) -> Vec<usize> {
        let mut result = vec![0; self.options.len()];
        for &option in self.votes.values() {
            if let Some(count) = result.get_mut(option) {
                *count += 1;
            }
        }
        result
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Giveaway {
    pub channel_id: u64,
    pub creator_id: u64,
    pub prize: String,
    pub winner_count: usize,
    pub entrants: BTreeSet<u64>,
    pub winners: Vec<u64>,
    pub previous_winners: BTreeSet<u64>,
    pub ends_at: i64,
    pub ended: bool,
    pub published: bool,
    pub cancelled: bool,
}

impl Giveaway {
    pub fn draw(&mut self) {
        let mut eligible: Vec<_> = self
            .entrants
            .iter()
            .copied()
            .filter(|id| !self.previous_winners.contains(id))
            .collect();
        eligible.shuffle(&mut rand::thread_rng());
        eligible.truncate(self.winner_count);
        self.winners = eligible;
        self.previous_winners.extend(&self.winners);
        self.ended = true;
        self.published = false;
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChannelLock {
    pub existed: bool,
    pub allow: u64,
    pub deny: u64,
}

pub fn duration(input: &str, maximum: u64) -> Result<u64> {
    ensure!(
        input.is_ascii() && input.len() >= 2,
        "Use a duration such as 30s, 10m, 2h or 7d."
    );
    let (number, unit) = input.split_at(input.len() - 1);
    let multiplier = match unit.to_ascii_lowercase().as_str() {
        "s" => 1,
        "m" => 60,
        "h" => 3600,
        "d" => 86400,
        _ => anyhow::bail!("Use s, m, h or d for the duration."),
    };
    let seconds = number
        .parse::<u64>()?
        .checked_mul(multiplier)
        .ok_or_else(|| anyhow::anyhow!("Duration is too large."))?;
    ensure!(
        seconds > 0 && seconds <= maximum,
        "Duration must be between 1 second and {} days.",
        maximum / 86400
    );
    Ok(seconds)
}

pub fn snowflake(input: &str) -> Result<u64> {
    let id = input
        .trim_matches(|c: char| matches!(c, '<' | '>' | '@' | '&' | '#' | '!'))
        .parse::<u64>()?;
    ensure!(id > 0, "Enter a valid Discord ID or mention.");
    Ok(id)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn durations_are_bounded_and_do_not_overflow() {
        assert_eq!(duration("2h", 86400).unwrap(), 7200);
        for invalid in ["0s", "1x", "25h", "18446744073709551615d", "-1s", "🦀"] {
            assert!(duration(invalid, 86400).is_err());
        }
    }

    #[test]
    fn each_voter_has_one_changeable_vote_and_expired_votes_are_rejected() {
        let mut poll = Poll {
            channel_id: 1,
            creator_id: 2,
            question: "Q".into(),
            options: vec!["A".into(), "B".into()],
            votes: HashMap::new(),
            ends_at: 100,
            closed: false,
            published: false,
        };
        poll.vote(5, 0, 1).unwrap();
        poll.vote(5, 1, 2).unwrap();
        assert_eq!(poll.counts(), vec![0, 1]);
        assert!(poll.vote(6, 0, 100).is_err());
        assert!(poll.vote(6, 2, 99).is_err());
        let restored: Poll = serde_json::from_str(&serde_json::to_string(&poll).unwrap()).unwrap();
        assert_eq!(restored.counts(), vec![0, 1]);
    }

    #[test]
    fn draws_are_unique_and_rerolls_exclude_previous_winners() {
        let mut giveaway = Giveaway {
            channel_id: 1,
            creator_id: 2,
            prize: "Test".into(),
            winner_count: 3,
            entrants: (1..=5).collect(),
            winners: vec![],
            previous_winners: BTreeSet::new(),
            ends_at: 100,
            ended: false,
            published: false,
            cancelled: false,
        };
        giveaway.draw();
        assert_eq!(giveaway.winners.len(), 3);
        let first = giveaway.winners.clone();
        giveaway.draw();
        assert_eq!(giveaway.winners.len(), 2);
        assert!(giveaway.winners.iter().all(|id| !first.contains(id)));
        giveaway.draw();
        assert!(giveaway.winners.is_empty());
    }
}
