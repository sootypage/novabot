use serde::{Deserialize, Serialize};

use crate::storage;

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct CommandSettings {
    #[serde(default = "default_true")]
    pub ban: bool,

    #[serde(default = "default_true")]
    pub kick: bool,

    #[serde(default = "default_true")]
    pub unban: bool,

    #[serde(default = "default_true")]
    pub warn: bool,

    #[serde(default = "default_true")]
    pub warnings: bool,

    #[serde(default = "default_true")]
    pub help: bool,

    #[serde(default = "default_true")]
    pub ping: bool,

    #[serde(default = "default_true")]
    pub serverinfo: bool,

    #[serde(default = "default_true")]
    pub userinfo: bool,

    #[serde(default = "default_true")]
    pub botinfo: bool,

    #[serde(default = "default_true")]
    pub settings: bool,

    #[serde(default = "default_true")]
    pub verify: bool,

    #[serde(default = "default_true")]
    pub join: bool,

    #[serde(default = "default_true")]
    pub leave: bool,

    #[serde(default = "default_true")]
    pub play: bool,

    #[serde(default = "default_true")]
    pub skip: bool,

    #[serde(default = "default_true")]
    pub pause: bool,

    #[serde(default = "default_true")]
    pub resume: bool,

    #[serde(default = "default_true")]
    pub stop: bool,

    #[serde(default = "default_true")]
    pub queue: bool,

    #[serde(default = "default_true")]
    pub nowplaying: bool,

    #[serde(default = "default_true")]
    pub volume: bool,

    #[serde(default = "default_true")]
    pub playlist: bool,
}

fn default_true() -> bool {
    true
}

impl Default for CommandSettings {
    fn default() -> Self {
        Self {
            ban: true,
            kick: true,
            unban: true,
            warn: true,
            warnings: true,

            help: true,
            ping: true,
            serverinfo: true,
            userinfo: true,
            botinfo: true,
            settings: true,

            verify: true,

            join: true,
            leave: true,
            play: true,
            skip: true,
            pause: true,
            resume: true,
            stop: true,
            queue: true,
            nowplaying: true,
            volume: true,
            playlist: true,
        }
    }
}

impl CommandSettings {
    pub fn is_enabled(&self, command: &str) -> bool {
        match command {
            "ban" => self.ban,
            "kick" => self.kick,
            "unban" => self.unban,
            "warn" => self.warn,
            "warnings" => self.warnings,

            "help" => self.help,
            "ping" => self.ping,
            "serverinfo" | "server-info" => self.serverinfo,
            "userinfo" | "user-info" => self.userinfo,
            "botinfo" | "bot-info" => self.botinfo,
            "settings" => self.settings,

            "verify" => self.verify,

            "join" => self.join,
            "leave" => self.leave,
            "play" => self.play,
            "skip" => self.skip,
            "pause" => self.pause,
            "resume" => self.resume,
            "stop" => self.stop,
            "queue" => self.queue,
            "nowplaying" | "now-playing" | "np" => self.nowplaying,
            "volume" | "vol" => self.volume,
            "playlist" => self.playlist,

            _ => true,
        }
    }

    pub fn load(guild_id: u64) -> CommandSettings {
        match storage::load_json(
            guild_id,
            "commands.json",
        ) {
            Ok(Some(settings)) => settings,

            Ok(None) => {
                let settings = CommandSettings::default();

                if let Err(error) = storage::save_json(
                    guild_id,
                    "commands.json",
                    &settings,
                ) {
                    eprintln!(
                        "Failed to create commands.json: {:?}",
                        error
                    );
                }

                settings
            }

            Err(error) => {
                eprintln!(
                    "Failed to load commands.json: {:?}",
                    error
                );

                CommandSettings::default()
            }
        }
    }
}