use serde::{Deserialize, Serialize};

use serenity::{
    model::channel::Message,
    prelude::*,
};

use crate::storage;

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct ServerSettings {
    #[serde(default = "default_prefix")]
    pub prefix: String,

    // =========================
    // WELCOME SYSTEM
    // =========================

    #[serde(default)]
    pub welcome_enabled: bool,

    #[serde(default)]
    pub welcome_channel: Option<u64>,

    #[serde(default = "default_welcome_message")]
    pub welcome_message: String,

    // =========================
    // MODERATION
    // =========================

    #[serde(default = "default_true")]
    pub warnings_enabled: bool,

    #[serde(default)]
    pub logging_enabled: bool,

    #[serde(default)]
    pub logging_channel: Option<u64>,

    // =========================
    // VERIFICATION
    // =========================

    #[serde(default)]
    pub verification_enabled: bool,

    #[serde(default)]
    pub verification_channel: Option<u64>,

    #[serde(default)]
    pub verification_role: Option<u64>,

    #[serde(default = "default_verification_message")]
    pub verification_message: String,
}

fn default_prefix() -> String {
    "!".to_string()
}

fn default_true() -> bool {
    true
}

fn default_welcome_message() -> String {
    "👋 Welcome {user} to {server}! You are member #{member_count}."
        .to_string()
}

fn default_verification_message() -> String {
    "🛡️ Welcome! Please use `!verify` to verify yourself."
        .to_string()
}

impl Default for ServerSettings {
    fn default() -> Self {
        Self {
            prefix: default_prefix(),

            welcome_enabled: false,
            welcome_channel: None,
            welcome_message: default_welcome_message(),

            warnings_enabled: true,
            logging_enabled: false,
            logging_channel: None,

            verification_enabled: false,
            verification_channel: None,
            verification_role: None,
            verification_message: default_verification_message(),
        }
    }
}

pub async fn execute(
    ctx: &Context,
    msg: &Message,
    _args: &[&str],
) {
    let guild_id = match msg.guild_id {
        Some(id) => id,
        None => {
            let _ = msg.channel_id.say(
                &ctx.http,
                "❌ This command can only be used in a server.",
            ).await;

            return;
        }
    };

    let settings: ServerSettings =
        match storage::load_json(
            guild_id.get(),
            "settings.json",
        ) {
            Ok(Some(settings)) => settings,

            Ok(None) => {
                let settings = ServerSettings::default();

                if let Err(error) = storage::save_json(
                    guild_id.get(),
                    "settings.json",
                    &settings,
                ) {
                    eprintln!(
                        "Failed to create default settings: {:?}",
                        error
                    );

                    return;
                }

                settings
            }

            Err(error) => {
                eprintln!(
                    "Failed to load server settings: {:?}",
                    error
                );

                let _ = msg.channel_id.say(
                    &ctx.http,
                    "❌ I couldn't load the server settings.",
                ).await;

                return;
            }
        };

    let welcome_channel = match settings.welcome_channel {
        Some(channel_id) => {
            format!("<#{}>", channel_id)
        }

        None => "Not set".to_string(),
    };

    let logging_channel = match settings.logging_channel {
        Some(channel_id) => {
            format!("<#{}>", channel_id)
        }

        None => "Not set".to_string(),
    };

    let verification_channel =
        match settings.verification_channel {
            Some(channel_id) => {
                format!("<#{}>", channel_id)
            }

            None => "Not set".to_string(),
        };

    let verification_role =
        match settings.verification_role {
            Some(role_id) => {
                format!("<@&{}>", role_id)
            }

            None => "Not set".to_string(),
        };

    let response = format!(
        "⚙️ **Server Settings**\n\n\
         **General**\n\
         • Prefix: `{}`\n\n\
         **👋 Welcome System**\n\
         • Enabled: `{}`\n\
         • Channel: {}\n\
         • Message: `{}`\n\n\
         **🛡️ Moderation**\n\
         • Warnings: `{}`\n\
         • Logging: `{}`\n\
         • Log channel: {}\n\n\
         **🛡️ Verification**\n\
         • Enabled: `{}`\n\
         • Channel: {}\n\
         • Role: {}",
        settings.prefix,

        if settings.welcome_enabled {
            "Enabled"
        } else {
            "Disabled"
        },

        welcome_channel,
        settings.welcome_message,

        if settings.warnings_enabled {
            "Enabled"
        } else {
            "Disabled"
        },

        if settings.logging_enabled {
            "Enabled"
        } else {
            "Disabled"
        },

        logging_channel,

        if settings.verification_enabled {
            "Enabled"
        } else {
            "Disabled"
        },

        verification_channel,
        verification_role,
    );

    let _ = msg.channel_id
        .say(&ctx.http, response)
        .await;
}