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
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn older_settings_keep_defaults_for_missing_fields() {
        let settings: SecuritySettings =
            serde_json::from_str(r#"{"blocked_words":["scam"]}"#).unwrap();
        assert!(settings.scam_image_detection_enabled);
        assert!(settings.blocked_words.contains("scam"));
        assert!(settings.exempt_users.is_empty());
    }
}
