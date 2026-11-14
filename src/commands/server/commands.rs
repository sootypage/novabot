use serde::{Deserialize, Serialize};

use crate::storage;

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct CommandSettings {
    #[serde(default = "default_true")]
    pub weekly: bool,
    #[serde(default = "default_true")]
    pub monthly: bool,
    #[serde(default = "default_true")]
    pub jobs: bool,
    #[serde(default = "default_true")]
    pub job: bool,
    #[serde(default = "default_true")]
    pub fish: bool,
    #[serde(default = "default_true")]
    pub mine: bool,
    #[serde(default = "default_true")]
    pub hunt: bool,
    #[serde(default = "default_true")]
    pub shop: bool,
    #[serde(default = "default_true")]
    pub buy: bool,
    #[serde(default = "default_true")]
    pub sell: bool,
    #[serde(default = "default_true")]
    pub inventory: bool,
    #[serde(default = "default_true")]
    pub profile: bool,
    #[serde(default = "default_true")]
    pub crime: bool,
    #[serde(default = "default_true")]
    pub coinflip: bool,
    #[serde(default = "default_true")]
    pub slots: bool,
    #[serde(default = "default_true")]
    pub quests: bool,
    #[serde(default = "default_true")]
    pub cooldowns: bool,
    #[serde(default = "default_true")]
    pub levelroles: bool,

    #[serde(default = "default_true")]
    pub ticket: bool,
    #[serde(default = "default_true")]
    pub reactionrole: bool,
    #[serde(default = "default_true")]
    pub giveaway: bool,
    #[serde(default = "default_true")]
    pub poll: bool,
    #[serde(default = "default_true")]
    pub timeout: bool,
    #[serde(default = "default_true")]
    pub untimeout: bool,
    #[serde(default = "default_true")]
    pub lock: bool,
    #[serde(default = "default_true")]
    pub unlock: bool,
    #[serde(default = "default_true")]
    pub clear: bool,
    #[serde(default = "default_true")]
    pub slowmode: bool,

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
    pub security: bool,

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

    // Economy commands
    #[serde(default = "default_true")]
    pub balance: bool,
    #[serde(default = "default_true")]
    pub pay: bool,
    #[serde(default = "default_true")]
    pub daily: bool,
    #[serde(default = "default_true")]
    pub work: bool,
    #[serde(default = "default_true")]
    pub deposit: bool,
    #[serde(default = "default_true")]
    pub withdraw: bool,
    #[serde(default = "default_true")]
    pub leaderboard: bool,
    #[serde(default = "default_true")]
    pub economy: bool,
    #[serde(default = "default_true")]
    pub gamble: bool,
    #[serde(default = "default_true")]
    pub give: bool,
    #[serde(default = "default_true")]
    pub steal: bool,

    // Leveling commands
    #[serde(default = "default_true")]
    pub rank: bool,
    #[serde(default = "default_true")]
    pub level: bool,
    #[serde(default = "default_true")]
    pub xpleaderboard: bool,
}

fn default_true() -> bool {
    true
}

impl Default for CommandSettings {
    fn default() -> Self {
        Self {
            weekly: true,
            monthly: true,
            jobs: true,
            job: true,
            fish: true,
            mine: true,
            hunt: true,
            shop: true,
            buy: true,
            sell: true,
            inventory: true,
            profile: true,
            crime: true,
            coinflip: true,
            slots: true,
            quests: true,
            cooldowns: true,
            levelroles: true,
            ticket: true,
            reactionrole: true,
            giveaway: true,
            poll: true,
            timeout: true,
            untimeout: true,
            lock: true,
            unlock: true,
            clear: true,
            slowmode: true,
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
            security: true,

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

            balance: true,
            pay: true,
            daily: true,
            work: true,
            deposit: true,
            withdraw: true,
            leaderboard: true,
            economy: true,
            gamble: true,
            give: true,
            steal: true,
            rank: true,
            level: true,
            xpleaderboard: true,
        }
    }
}

impl CommandSettings {
    pub fn is_enabled(&self, command: &str) -> bool {
        match command {
            "weekly" => self.weekly,
            "monthly" => self.monthly,
            "jobs" => self.jobs,
            "job" => self.job,
            "fish" => self.fish,
            "mine" => self.mine,
            "hunt" => self.hunt,
            "shop" => self.shop,
            "buy" => self.buy,
            "sell" => self.sell,
            "inventory" => self.inventory,
            "profile" => self.profile,
            "crime" => self.crime,
            "coinflip" => self.coinflip,
            "slots" => self.slots,
            "quests" => self.quests,
            "cooldowns" => self.cooldowns,
            "levelroles" => self.levelroles,
            "ticket" => self.ticket,
            "reactionrole" => self.reactionrole,
            "giveaway" => self.giveaway,
            "poll" => self.poll,
            "timeout" => self.timeout,
            "untimeout" => self.untimeout,
            "lock" => self.lock,
            "unlock" => self.unlock,
            "clear" => self.clear,
            "slowmode" => self.slowmode,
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
            "security" => self.security,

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

            "balance" | "bal" => self.balance,
            "pay" => self.pay,
            "daily" => self.daily,
            "work" => self.work,
            "deposit" => self.deposit,
            "withdraw" => self.withdraw,
            "leaderboard" | "richest" => self.leaderboard,
            "economy" => self.economy,
            "gamble" => self.gamble,
            "give" => self.give,
            "steal" | "rob" => self.steal,

            "rank" => self.rank,
            "level" => self.level,
            "xpleaderboard" => self.xpleaderboard,

            // Unknown commands are not controlled here.
            _ => true,
        }
    }

    pub fn load(guild_id: u64) -> CommandSettings {
        match storage::load_json(guild_id, "commands.json") {
            Ok(Some(settings)) => settings,

            Ok(None) => {
                let settings = CommandSettings::default();

                if let Err(error) = storage::save_json(guild_id, "commands.json", &settings) {
                    eprintln!("Failed to create commands.json: {:?}", error);
                }

                settings
            }

            Err(error) => {
                eprintln!("Failed to load commands.json: {:?}", error);
                CommandSettings::default()
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn old_command_files_enable_new_features_and_saved_switches_are_respected() {
        let mut settings: CommandSettings = serde_json::from_str(r#"{"ban":false}"#).unwrap();
        assert!(!settings.is_enabled("ban"));
        assert!(settings.is_enabled("ticket"));
        assert!(settings.is_enabled("poll"));
        settings.reactionrole = false;
        let restored: CommandSettings =
            serde_json::from_str(&serde_json::to_string(&settings).unwrap()).unwrap();
        assert!(!restored.is_enabled("reactionrole"));
        assert!(restored.is_enabled("giveaway"));
    }
}
