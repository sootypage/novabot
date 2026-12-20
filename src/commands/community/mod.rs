mod economy;
mod events;
mod games;
mod giveaways;
mod moderation;
mod roles;
pub mod staff;
mod tickets;

pub use moderation::record as record_moderation;

use std::{fmt, sync::Arc};

use anyhow::Result;
use serenity::{all::*, prelude::Context};

use crate::{commands::helpers, storage};

#[derive(Debug)]
struct UserError(String);

impl fmt::Display for UserError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for UserError {}

fn problem(message: impl Into<String>) -> anyhow::Error {
    UserError(message.into()).into()
}

fn require(condition: bool, message: impl Into<String>) -> Result<()> {
    if condition {
        Ok(())
    } else {
        Err(problem(message))
    }
}

pub struct Invocation<'a> {
    ctx: &'a Context,
    msg: &'a Message,
    args: &'a [&'a str],
}

impl<'a> Invocation<'a> {
    pub fn new(ctx: &'a Context, msg: &'a Message, args: &'a [&'a str]) -> Self {
        Self { ctx, msg, args }
    }

    fn guild_id(&self) -> Result<GuildId> {
        self.msg
            .guild_id
            .ok_or_else(|| problem("Use this command in a server."))
    }

    fn user(&self) -> UserId {
        self.msg.author.id
    }

    fn http(&self) -> &Http {
        &self.ctx.http
    }

    fn bot(&self) -> UserId {
        self.ctx.cache.current_user().id
    }

    pub(crate) fn channel_arg(&self, index: usize) -> Result<ChannelId> {
        self.args
            .get(index)
            .map(|value| helpers::parse_channel_id(value))
            .filter(|id| *id != 0)
            .map(ChannelId::new)
            .ok_or_else(|| problem("Specify a channel by mention or ID."))
    }

    fn role_arg(&self, index: usize) -> Result<RoleId> {
        self.args
            .get(index)
            .map(|value| helpers::parse_role_id(value))
            .filter(|id| *id != 0)
            .map(RoleId::new)
            .ok_or_else(|| problem("Specify a role by mention or ID."))
    }

    fn user_arg(&self, index: usize) -> Result<UserId> {
        self.args
            .get(index)
            .map(|value| helpers::parse_user_id(value))
            .filter(|id| *id != 0)
            .map(UserId::new)
            .ok_or_else(|| problem("Specify a member by mention or ID."))
    }

    fn value<T: std::str::FromStr>(&self, index: usize, usage: &str) -> Result<T> {
        self.args
            .get(index)
            .and_then(|arg| arg.parse().ok())
            .ok_or_else(|| problem(usage))
    }

    fn text(&self, start: usize, max_chars: usize, usage: &str) -> Result<String> {
        let text = self.args.get(start..).unwrap_or_default().join(" ");
        require(!text.is_empty() && text.chars().count() <= max_chars, usage)?;
        Ok(text)
    }

    fn reason(&self, start: usize) -> String {
        let reason: String = self
            .args
            .get(start..)
            .unwrap_or_default()
            .join(" ")
            .chars()
            .take(300)
            .collect();
        if reason.is_empty() {
            "No reason given.".into()
        } else {
            reason
        }
    }

    async fn reply(&self, content: impl Into<String>) -> Result<()> {
        self.msg
            .channel_id
            .send_message(self.http(), message(content))
            .await?;
        Ok(())
    }

    async fn private(&self, content: impl Into<String>) -> Result<()> {
        if self.msg.guild_id.is_none() {
            return self.reply(content).await;
        }
        self.user()
            .direct_message(self.http(), message(content))
            .await
            .map_err(|_| {
                problem("I couldn't send you a DM. Check your direct message settings.")
            })?;
        self.reply("Sent you a DM.").await
    }

    async fn guild(&self) -> Result<PartialGuild> {
        Ok(self.guild_id()?.to_partial_guild(self.ctx).await?)
    }

    pub async fn require_guild(&self, permission: Permissions) -> Result<PartialGuild> {
        let guild = self.guild().await?;
        let member = guild.member(self.http(), self.user()).await?;
        require(
            guild_permissions(&guild, &member).contains(permission),
            format!(
                "You need the {} permission.",
                permission.get_permission_names().join(", ")
            ),
        )?;
        Ok(guild)
    }

    pub(crate) async fn channel(&self, id: ChannelId) -> Result<GuildChannel> {
        let guild_id = self.guild_id()?;
        match id.to_channel(self.http()).await? {
            Channel::Guild(channel) if channel.guild_id == guild_id => Ok(channel),
            _ => Err(problem("Choose a channel from this server.")),
        }
    }

    pub async fn report_error(&self, error: anyhow::Error) {
        if let Some(error) = error.downcast_ref::<UserError>() {
            let _ = self.reply(error.to_string()).await;
        } else {
            eprintln!("Discord command failed: {error:#}");
            let _ = self
                .reply("NovaBot couldn't complete that action. Check its permissions and logs.")
                .await;
        }
    }
}

fn guild_permissions(guild: &PartialGuild, member: &Member) -> Permissions {
    if guild.owner_id == member.user.id {
        return Permissions::all();
    }
    let mut permissions = guild
        .roles
        .get(&RoleId::new(guild.id.get()))
        .map_or(Permissions::empty(), |role| role.permissions);
    for role in member.roles.iter().filter_map(|id| guild.roles.get(id)) {
        permissions |= role.permissions;
    }
    if permissions.administrator() {
        Permissions::all()
    } else {
        permissions
    }
}

fn message(content: impl Into<String>) -> CreateMessage {
    let content: String = content.into().chars().take(1900).collect();
    CreateMessage::new()
        .content(content)
        .allowed_mentions(CreateAllowedMentions::new())
}

fn duration(input: &str, max_seconds: i64) -> Result<i64> {
    let index = input.len().saturating_sub(1);
    let (amount, unit) = input.split_at_checked(index).unwrap_or(("", ""));
    let multiplier = match unit {
        "s" => 1,
        "m" => 60,
        "h" => 3600,
        "d" => 86400,
        "w" => 604800,
        _ => 0,
    };
    amount
        .parse::<i64>()
        .ok()
        .and_then(|value| value.checked_mul(multiplier))
        .filter(|value| (1..=max_seconds).contains(value))
        .ok_or_else(|| {
            problem("Enter a valid duration such as 30m, 2h, or 7d within the command's limit.")
        })
}

fn now() -> i64 {
    chrono::Utc::now().timestamp()
}

pub fn help(topic: &str) -> Option<&'static str> {
    match topic {
        "moderation" => Some("**Moderation**\n!ban / !kick / !unban / !warn / !warnings\n!timeout @user 10m [reason] · !untimeout @user · !tempban @user 7d [reason]\n!purge <1–100> [@user] · !lockdown #channel · !unlock #channel\n!nick @user <name> · !modnote @user <note> · !case <number> · !cases @user"),
        "support" | "tickets" | "reports" => Some("**Support**\nStaff setup: !ticket setup @staff-role\n!ticket open <topic> · !ticket claim · !ticket close [reason] · !ticket reopen <number>\n!ticket add @user · !ticket transfer @staff · !ticket transcript [number]\n!report @user <reason> · !report status <number> · !appeal <case> <message>\nFor private intake, DM !report server <server ID> <user ID> <reason> or !appeal server <server ID> <case> <message>.\nStaff: !report inbox · !report view <number> · !report resolve <number> <note>"),
        "events" => Some("**Events and reminders**\n!event create <name> | <YYYY-MM-DDTHH:MM> [region/city]\n!event next · !event attendance <id>\n!remindme 30m <message> · !reminders · !reminder cancel <id>\n!countdown <date/time> [region/city] · !timestamp <date/time> [region/city]\n!timezone set <region/city> · !timezone clear · !time [@user]"),
        "games" | "fun" => Some("**Games**\n!joke · !coinflip · !roll [sides]\n!hangman [animals|minecraft|space] · !hangman guess <letter>\n!trivia [science|geography|minecraft] · !trivia answer <answer>\n!connect4 @user · !connect4 accept · !connect4 drop <1–7> · !connect4 quit\n!rps @user · send moves to NovaBot in DMs using the challenge code"),
        "shop" | "economy" | "leveling" => Some("**Economy and leveling**\n!shop · !buy <item> · !inventory · !use <item> · !sell <item>\n!profile [@user] · !achievements · !rewards · !quest [claim] · !streak\n!balance [@user] · !daily · !work · !leaderboard\n!pay @user <amount> · !give @user <amount> · !steal @user · !gamble <amount>\n!deposit <amount|all> · !withdraw <amount|all>\n!rank [@user] · !level [@user] · !xpleaderboard"),
        "staff" | "security" => Some("**Security and staff**\n!security status · !security incidents · !security reloadimages\n!quarantine setup @role · !quarantine @user [reason] · !quarantine release @user\n!inviteaudit · !permissions @user [#channel] · !botcheck [#channel] · !audit [action]\n!config show [settings|commands|security] · !config export"),
        "roles" => Some("**Reaction roles and rules**\n!reactionrole add #channel <message ID> <emoji> @role\n!reactionrole remove #channel <message ID> <emoji> · !reactionrole list\n!rules · !rules set #channel · !patchnotes [version]"),
        "voice" | "tempvoice" | "vc" => Some("**Temp voice channels**\n!tempvoice setup #voice-channel [#category] — join the hub to create a personal channel\n!tempvoice — show the current configuration\n!tempvoice disable — turn temp voice off\nPersonal channels delete themselves when empty."),
        "giveaways" | "giveaway" => Some("**Giveaways**\n!giveaway start #channel 1h [winners] <prize> — members enter by reacting 🎉\n!giveaway end <id> — end early and draw a winner\n!giveaway reroll <id> — draw again (previous winners excluded)\n!giveaway list — show active giveaways"),
        "automod" => Some("**Automod**\n!automod on/off — master switch\n!automod spam|caps|invites|mentions|repeats|links|words on/off\n!automod status — show current filters\nCommands (messages starting with ! , . ?) are exempt from filters."),
        "music" => Some("**Music**\n!join · !leave · !play <song/URL/playlist> · !skip · !pause · !resume\n!stop · !queue · !nowplaying · !volume <1-100> · !playlist\nSet RADIO_PLAYLIST_URL in .env for 24/7 radio when the queue is empty."),
        "ai" => Some("**AI chat**\nMention NovaBot or use !ai setup to mark an AI channel.\n!ai on/off · !ai status · !ai help"),
        "changelog" | "updates" | "patchnotes" => Some("**Changelog**\n!changelog set #channel — post update notes there when the bot version changes\n!changelog — show the latest changelog here\n!changelog status · !changelog disable"),
        _ => None,
    }
}

pub async fn dispatch(ctx: &Context, msg: &Message, name: &str, args: &[&str]) {
    let command = Invocation::new(ctx, msg, args);
    let result = match name {
        "timeout" | "untimeout" | "tempban" | "purge" | "clear" | "lockdown" | "unlock"
        | "nick" | "modnote" | "case" | "cases" => moderation::execute(&command, name).await,
        "ticket" | "report" | "appeal" => tickets::execute(&command, name).await,
        "reactionrole" | "reactionroles" => roles::execute(&command).await,
        "rules" | "patchnotes" | "quarantine" | "inviteaudit" | "permissions" | "botcheck"
        | "audit" | "config" => staff::execute(&command, name).await,
        "remindme" | "reminders" | "reminder" | "event" | "countdown" | "timestamp"
        | "timezone" | "time" => events::execute(&command, name).await,
        "giveaway" | "giveaways" => giveaways::execute(&command, name).await,
        "joke" | "hangman" | "trivia" | "connect4" | "rps" => games::execute(&command, name).await,
        "shop" | "buy" | "inventory" | "use" | "sell" | "profile" | "achievements" | "rewards"
        | "quest" | "streak" => economy::execute(&command, name).await,
        _ => return,
    };
    if let Err(error) = result {
        command.report_error(error).await;
    }
}

pub async fn reaction(ctx: &Context, reaction: Reaction, added: bool) {
    if let Err(error) = roles::reaction(ctx, reaction, added).await {
        eprintln!("Reaction role update failed: {error:#}");
    }
}

pub async fn interaction(ctx: &Context, interaction: Interaction) {
    if let Interaction::Component(component) = interaction {
        if let Err(error) = events::interaction(&ctx.http, &component).await {
            eprintln!("Event interaction failed: {error:#}");
        }
    }
}

pub async fn run_jobs(http: Arc<Http>) {
    let mut interval = tokio::time::interval(std::time::Duration::from_secs(30));
    interval.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
    loop {
        interval.tick().await;
        let Ok(directory) = storage::storage_directory() else {
            continue;
        };
        let Ok(entries) = std::fs::read_dir(directory) else {
            continue;
        };
        for entry in entries.flatten() {
            let Ok(id) = entry.file_name().to_string_lossy().parse::<u64>() else {
                continue;
            };
            if let Err(error) = moderation::expire_bans(&http, id).await {
                eprintln!("Temporary bans for {id}: {error:#}");
            }
            if let Err(error) = events::deliver_reminders(&http, id).await {
                eprintln!("Reminders for {id}: {error:#}");
            }
            if let Err(error) = giveaways::deliver(&http, id).await {
                eprintln!("Giveaways for {id}: {error:#}");
            }
        }
    }
}
