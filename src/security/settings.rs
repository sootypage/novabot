use serde::{Deserialize, Serialize};
use std::collections::HashSet;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct SecuritySettings {
    pub log_channel_id: Option<u64>,
    pub anti_raid_enabled: bool,
    pub anti_spam_enabled: bool,
    pub anti_nuke_enabled: bool,
    pub blocked_links: HashSet<String>,
    pub blocked_words: HashSet<String>,
    pub scam_image_detection_enabled: bool,
    pub exempt_roles: HashSet<u64>,
    pub exempt_users: HashSet<u64>,

    // Automod filters (all gated by `automod_enabled` except links/words,
    // which keep their own switches and default to on).
    pub automod_enabled: bool,
    pub caps_enabled: bool,
    pub invite_enabled: bool,
    pub mention_enabled: bool,
    pub repeat_enabled: bool,
    pub blocked_links_enabled: bool,
    pub blocked_words_enabled: bool,
}

impl Default for SecuritySettings {
    fn default() -> Self {
        Self {
            log_channel_id: None,
            anti_raid_enabled: false,
            anti_spam_enabled: false,
            anti_nuke_enabled: false,
            blocked_links: HashSet::new(),
            blocked_words: HashSet::new(),
            scam_image_detection_enabled: true,
            exempt_roles: HashSet::new(),
            exempt_users: HashSet::new(),
            automod_enabled: false,
            caps_enabled: true,
            invite_enabled: true,
            mention_enabled: true,
            repeat_enabled: true,
            blocked_links_enabled: true,
            blocked_words_enabled: true,
        }
    }
}
