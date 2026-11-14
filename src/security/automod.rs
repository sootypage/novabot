use std::{
    collections::{HashMap, VecDeque},
    hash::{Hash, Hasher},
    time::{Duration, Instant},
};

#[derive(Default)]
pub struct SpamTracker {
    messages: HashMap<(u64, u64), VecDeque<(Instant, u64)>>,
    last_cleanup: Option<Instant>,
}

impl SpamTracker {
    pub fn record(&mut self, guild: u64, user: u64, content: &str, now: Instant) -> bool {
        let window = Duration::from_secs(20);
        if self
            .last_cleanup
            .is_none_or(|last| now.duration_since(last) >= Duration::from_secs(60))
        {
            self.messages.retain(|_, entries| {
                entries
                    .back()
                    .is_some_and(|(time, _)| now.duration_since(*time) < window)
            });
            self.last_cleanup = Some(now);
        }
        let mut hasher = std::collections::hash_map::DefaultHasher::new();
        content.trim().to_lowercase().hash(&mut hasher);
        let hash = hasher.finish();
        let entries = self.messages.entry((guild, user)).or_default();
        while entries
            .front()
            .is_some_and(|(time, _)| now.duration_since(*time) >= window)
        {
            entries.pop_front();
        }
        entries.push_back((now, hash));
        let burst = entries
            .iter()
            .filter(|(time, _)| now.duration_since(*time) < Duration::from_secs(8))
            .count()
            >= 6;
        let repeated = content.trim().len() >= 5
            && entries.iter().filter(|(_, value)| *value == hash).count() >= 4;
        // Store only enough events to evaluate the rules, even during floods.
        while entries.len() > 20 {
            entries.pop_front();
        }
        burst || repeated
    }
}

#[derive(Default)]
pub struct RaidTracker {
    joins: HashMap<u64, VecDeque<Instant>>,
    quarantine_until: HashMap<u64, Instant>,
}

impl RaidTracker {
    pub fn join(&mut self, guild: u64, now: Instant) -> bool {
        self.joins.retain(|_, joins| {
            joins
                .back()
                .is_some_and(|time| now.duration_since(*time) < Duration::from_secs(30))
        });
        self.quarantine_until.retain(|_, until| *until > now);
        let joins = self.joins.entry(guild).or_default();
        while joins
            .front()
            .is_some_and(|time| now.duration_since(*time) >= Duration::from_secs(30))
        {
            joins.pop_front();
        }
        joins.push_back(now);
        if joins.len() >= 10 {
            self.quarantine_until
                .insert(guild, now + Duration::from_secs(300));
            while joins.len() > 10 {
                joins.pop_front();
            }
        }
        self.quarantine_until.contains_key(&guild)
    }
}

pub async fn member_joined(
    ctx: &serenity::all::Context,
    member: &serenity::all::Member,
) -> anyhow::Result<()> {
    use serenity::all::*;
    let manager = ctx
        .data
        .read()
        .await
        .get::<super::SecurityManager>()
        .cloned();
    let Some(manager) = manager else {
        return Ok(());
    };
    let settings = manager.load_settings(member.guild_id.get())?;
    if !settings.anti_raid_enabled
        || member.user.bot
        || settings.exempt_users.contains(&member.user.id.get())
        || member
            .roles
            .iter()
            .any(|role| settings.exempt_roles.contains(&role.get()))
    {
        return Ok(());
    }
    if !manager
        .raid_tracker
        .lock()
        .await
        .join(member.guild_id.get(), Instant::now())
    {
        return Ok(());
    }
    let mut target = member.clone();
    let until = Timestamp::from_unix_timestamp(
        (chrono::Utc::now() + chrono::Duration::minutes(10)).timestamp(),
    )?;
    let result = target
        .disable_communication_until_datetime(&ctx.http, until)
        .await;
    let action = match &result {
        Ok(_) => "New member timed out for 10 minutes",
        Err(_) => "Timeout failed; check Moderate Members and role hierarchy",
    };
    if let Some(channel) = settings.log_channel_id {
        let text = format!("Anti-raid alert: 10 joins within 30 seconds triggered a 5-minute quarantine window.\nMember: <@{}>\n{}", member.user.id, action);
        if let Err(e) = ChannelId::new(channel)
            .send_message(
                &ctx.http,
                CreateMessage::new()
                    .content(text)
                    .allowed_mentions(CreateAllowedMentions::new()),
            )
            .await
        {
            eprintln!("Anti-raid logging: {}", e);
        }
    }
    result?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn bursts_are_per_user_and_server_and_expire() {
        let mut tracker = SpamTracker::default();
        let now = Instant::now();
        for i in 0..5 {
            assert!(!tracker.record(
                1,
                2,
                &format!("message {}", i),
                now + Duration::from_secs(i)
            ));
        }
        assert!(!tracker.record(2, 2, "separate server", now + Duration::from_secs(5)));
        assert!(!tracker.record(1, 3, "separate user", now + Duration::from_secs(5)));
        assert!(tracker.record(1, 2, "sixth message", now + Duration::from_secs(5)));
        assert!(!tracker.record(1, 2, "normal later message", now + Duration::from_secs(30)));
    }

    #[test]
    fn duplicate_spam_is_caught_without_burst_and_raid_quarantine_expires() {
        let now = Instant::now();
        let mut spam = SpamTracker::default();
        for i in 0..3 {
            assert!(!spam.record(1, 2, "duplicate", now + Duration::from_secs(i * 5)));
        }
        assert!(spam.record(1, 2, "duplicate", now + Duration::from_secs(15)));
        let mut raid = RaidTracker::default();
        for i in 0..9 {
            assert!(!raid.join(1, now + Duration::from_secs(i)));
        }
        assert!(raid.join(1, now + Duration::from_secs(9)));
        assert!(raid.join(1, now + Duration::from_secs(40)));
        assert!(!raid.join(2, now + Duration::from_secs(41)));
        assert!(!raid.join(1, now + Duration::from_secs(310)));
    }
}
