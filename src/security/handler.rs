use crate::security::SecurityManager;
use anyhow::Result;
use serenity::{
    model::{
        channel::Message,
        guild::Member,
        id::GuildId,
    },
    prelude::Context,
};
use std::{
    collections::{HashMap, VecDeque},
    hash::{Hash, Hasher},
    sync::{Mutex, OnceLock},
    time::{Duration, Instant},
};

// (guild_id, user_id) -> recent (instant, content hash) pairs.
static MESSAGE_HISTORY: OnceLock<Mutex<HashMap<(u64, u64), VecDeque<(Instant, u64)>>>> =
    OnceLock::new();

// guild_id -> join timestamps for anti-raid detection.
static JOIN_TIMES: OnceLock<Mutex<HashMap<GuildId, VecDeque<Instant>>>> = OnceLock::new();
// guild_id -> last anti-raid alert, to avoid alert spam.
static LAST_RAID_ALERT: OnceLock<Mutex<HashMap<GuildId, Instant>>> = OnceLock::new();

const SPAM_WINDOW: Duration = Duration::from_secs(5);
const SPAM_LIMIT: usize = 8;
const REPEAT_WINDOW: Duration = Duration::from_secs(15);
const REPEAT_LIMIT: usize = 3;
const RAID_WINDOW: Duration = Duration::from_secs(60);
const RAID_LIMIT: usize = 15;
const RAID_ALERT_COOLDOWN: Duration = Duration::from_secs(300);

fn history() -> &'static Mutex<HashMap<(u64, u64), VecDeque<(Instant, u64)>>> {
    MESSAGE_HISTORY.get_or_init(|| Mutex::new(HashMap::new()))
}

fn content_hash(content: &str) -> u64 {
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    content.hash(&mut hasher);
    hasher.finish()
}

/// Returns the automod violation reason for a message, if any.
fn automod_violation(
    msg: &Message,
    guild_key: u64,
    settings: &crate::security::settings::SecuritySettings,
) -> Option<&'static str> {
    let content_lower = msg.content.to_lowercase();

    if settings.invite_enabled
        && (content_lower.contains("discord.gg/")
            || content_lower.contains("discord.com/invite")
            || content_lower.contains("discordapp.com/invite"))
    {
        return Some("Discord invite link");
    }

    if settings.mention_enabled
        && (msg.mention_everyone || msg.mentions.len() > 5)
    {
        return Some("Mass mention");
    }

    let letters: Vec<char> = msg
        .content
        .chars()
        .filter(|c| c.is_alphabetic())
        .collect();

    if settings.caps_enabled
        && letters.len() >= 10
        && letters.iter().filter(|c| c.is_uppercase()).count() * 10 >= letters.len() * 7
    {
        return Some("Excessive caps");
    }

    // Spam and repeat tracking share one history per user.
    let key = (guild_key, msg.author.id.get());
    let hash = content_hash(&msg.content);
    let now = Instant::now();

    let Ok(mut map) = history().lock() else {
        return None;
    };

    let entry = map.entry(key).or_default();
    entry.retain(|(at, _)| now.duration_since(*at) < REPEAT_WINDOW);
    entry.push_back((now, hash));

    let in_spam_window = entry
        .iter()
        .filter(|(at, _)| now.duration_since(*at) < SPAM_WINDOW)
        .count();

    if settings.anti_spam_enabled && in_spam_window >= SPAM_LIMIT {
        return Some("Message spam");
    }

    let same_content = entry.iter().filter(|(_, h)| *h == hash).count();

    if settings.repeat_enabled && same_content >= REPEAT_LIMIT {
        return Some("Repeated message");
    }

    None
}

pub async fn handle_message(ctx: &Context, msg: &Message) -> Result<bool> {
    let guild_id = match msg.guild_id {
        Some(id) => id,
        None => return Ok(false),
    };

    let manager = {
        let data = ctx.data.read().await;
        data.get::<SecurityManager>().cloned()
    };

    let manager = match manager {
        Some(m) => m,
        None => return Ok(false),
    };

    let settings = super::load_settings(guild_id.get())?;

    let member = match msg.member.as_ref() {
        Some(m) => m,
        None => return Ok(false),
    };

    if settings.exempt_users.contains(&msg.author.id.get()) || is_exempt(member, &settings) {
        return Ok(false);
    }

    if msg.author.bot {
        return Ok(false);
    }

    for attachment in msg
        .attachments
        .iter()
        .filter(|_| settings.scam_image_detection_enabled)
    {
        let image_attachment = attachment
            .content_type
            .as_deref()
            .is_some_and(|kind| kind.starts_with("image/"))
            || std::path::Path::new(&attachment.filename)
                .extension()
                .and_then(|ext| ext.to_str())
                .is_some_and(|ext| {
                    ["jpg", "jpeg", "png", "webp", "gif"]
                        .iter()
                        .any(|kind| ext.eq_ignore_ascii_case(kind))
                });
        if image_attachment && attachment.size <= 8 * 1024 * 1024 {
            if let Ok(response) = reqwest::get(&attachment.url).await {
                let Ok(image_bytes) = response.bytes().await else {
                    continue;
                };
                if let Ok(image) = image::load_from_memory(&image_bytes) {
                    let detector = manager.image_detector.lock().await;
                    if detector.is_match(&image, 10) {
                        drop(detector);
                        msg.delete(&ctx.http).await?;

                        let timeout_duration = std::time::Duration::from_secs(7 * 24 * 60 * 60);
                        let future_date = serenity::model::Timestamp::from_unix_timestamp(
                            (chrono::Utc::now()
                                + chrono::Duration::seconds(timeout_duration.as_secs() as i64))
                            .timestamp(),
                        )
                        .unwrap();
                        let timed_out = match guild_id.member(&ctx.http, msg.author.id).await {
                            Ok(mut member) => member
                                .disable_communication_until_datetime(&ctx.http, future_date)
                                .await
                                .is_ok(),
                            Err(_) => false,
                        };
                        let action = if timed_out {
                            "Message deleted and user timed out for 7 days"
                        } else {
                            "Message deleted. Discord did not apply the timeout."
                        };
                        if let Err(error) =
                            log_security_action(ctx, msg, "Scam image detected", action, &settings)
                                .await
                        {
                            eprintln!("Couldn't log blocked scam image: {error:#}");
                        }
                        return Ok(true);
                    }
                }
            }
        }
    }

    // Automod filters don't apply to bot commands (prefix messages), so
    // things like `!play NEVER GONNA GIVE YOU UP` aren't eaten by the caps
    // filter. Blocked words/links below still apply to everything.
    let is_command = ["!", ",", ".", "?"]
        .iter()
        .any(|prefix| msg.content.starts_with(prefix));

    if settings.automod_enabled && !is_command {
        if let Some(reason) = automod_violation(msg, guild_id.get(), &settings) {
            msg.delete(&ctx.http).await?;
            if let Err(error) = log_security_action(
                ctx,
                msg,
                reason,
                "Message deleted by automod",
                &settings,
            )
            .await
            {
                eprintln!("Couldn't log automod action: {error:#}");
            }
            return Ok(true);
        }
    }

    let content_lower = msg.content.to_lowercase();

    if settings.blocked_links_enabled {
        for blocked_link in &settings.blocked_links {
        if content_lower.contains(blocked_link) {
            msg.delete(&ctx.http).await?;
            if let Err(error) = log_security_action(
                ctx,
                msg,
                "Blocked link detected",
                "Message deleted",
                &settings,
            )
            .await
            {
                eprintln!("Couldn't log blocked link: {error:#}");
            }
            return Ok(true);
        }
        }
    }

    if settings.blocked_words_enabled {
        for blocked_word in &settings.blocked_words {
            if content_lower.contains(blocked_word) {
                msg.delete(&ctx.http).await?;
                if let Err(error) = log_security_action(
                    ctx,
                    msg,
                    "Blocked word detected",
                    "Message deleted",
                    &settings,
                )
                .await
                {
                    eprintln!("Couldn't log blocked word: {error:#}");
                }
                return Ok(true);
            }
        }
    }

    Ok(false)
}

/// Anti-raid: alerts the security log channel when too many members join
/// in a short window. Called from `guild_member_addition`.
pub async fn handle_member_join(ctx: &Context, member: &Member) -> Result<()> {
    let guild_id = member.guild_id;

    let settings = super::load_settings(guild_id.get())?;
    if !settings.anti_raid_enabled {
        return Ok(());
    }

    let now = Instant::now();
    let count = {
        let mut joins = JOIN_TIMES
            .get_or_init(|| Mutex::new(HashMap::new()))
            .lock()
            .map_err(|_| anyhow::anyhow!("join lock poisoned"))?;
        let entry = joins.entry(guild_id).or_default();
        entry.retain(|at| now.duration_since(*at) < RAID_WINDOW);
        entry.push_back(now);
        entry.len()
    };

    if count < RAID_LIMIT {
        return Ok(());
    }

    // Throttle alerts to one per cooldown window.
    {
        let mut alerts = LAST_RAID_ALERT
            .get_or_init(|| Mutex::new(HashMap::new()))
            .lock()
            .map_err(|_| anyhow::anyhow!("alert lock poisoned"))?;

        let last_alert = alerts
            .entry(guild_id)
            .or_insert(now - RAID_ALERT_COOLDOWN);
        if now.duration_since(*last_alert) < RAID_ALERT_COOLDOWN {
            return Ok(());
        }
        *last_alert = now;
    }

    eprintln!(
        "[Security] Anti-raid alert in guild {guild_id}: {count} joins in the last minute"
    );

    if let Some(log_channel_id) = settings.log_channel_id {
        let _ = serenity::model::id::ChannelId::new(log_channel_id)
            .say(
                &ctx.http,
                format!(
                    "🚨 **Anti-raid alert**\n{count} members joined in the last minute. \
                     Latest join: {} (<@{}>). Consider enabling slowmode or raid protection.",
                    member.user.name, member.user.id
                ),
            )
            .await;
    }

    Ok(())
}

fn is_exempt(
    member: &serenity::model::guild::PartialMember,
    settings: &crate::security::settings::SecuritySettings,
) -> bool {
    if let Some(user) = &member.user {
        if settings.exempt_users.contains(&user.id.get()) {
            return true;
        }
    }

    for role_id in &member.roles {
        if settings.exempt_roles.contains(&role_id.get()) {
            return true;
        }
    }

    false
}

async fn log_security_action(
    ctx: &Context,
    msg: &Message,
    reason: &str,
    action: &str,
    settings: &crate::security::settings::SecuritySettings,
) -> Result<()> {
    if let Some(guild) = msg.guild_id {
        crate::commands::community::staff::record_incident(guild.get(), msg, reason, action)
            .await?;
    }
    if let Some(log_channel_id) = settings.log_channel_id {
        let channel = serenity::model::id::ChannelId::new(log_channel_id);

        let log_message = format!(
            "🚨 **Security Alert**\n\
             **User:** {} ({})\n\
             **Channel:** <#{}>\n\
             **Reason:** {}\n\
             **Action:** {}",
            msg.author.name, msg.author.id, msg.channel_id, reason, action
        );

        channel.say(&ctx.http, log_message).await?;
    }

    Ok(())
}
