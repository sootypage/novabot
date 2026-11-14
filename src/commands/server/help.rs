use serenity::all::*;

pub struct HelpCategory {
    pub name: &'static str,
    pub summary: &'static str,
    pub commands: &'static [(&'static str, &'static str)],
    pub note: &'static str,
}

pub const CATEGORIES: &[HelpCategory] = &[
    HelpCategory {
        name: "moderation", summary: "Warnings, timeouts, message clearing and channel controls",
        commands: &[
            ("ban <user_id> [reason]", "Ban a member. Requires Ban Members."),
            ("kick <user_id> [reason]", "Kick a member. Requires Kick Members."),
            ("unban <user_id>", "Unban a user. Requires Ban Members."),
            ("warn <user_id> [reason]", "Save a warning. Requires Moderate Members."),
            ("warnings <user_id>", "View saved warnings. Requires Moderate Members."),
            ("timeout @user <duration> [reason]", "Timeout a member, up to 28 days. Example: !timeout @user 10m Spam. Requires Moderate Members and a higher role."),
            ("untimeout @user [reason]", "Remove a timeout. Requires Moderate Members and a higher role."),
            ("clear <amount>", "Bulk-delete recent messages. Requires Manage Messages."),
            ("slowmode <seconds|off>", "Set slowmode (0-21600 seconds). Requires Manage Channels."),
            ("lock", "Deny @everyone sending in this channel. Staff and explicit overrides can still send. Requires Manage Channels."),
            ("unlock", "Restore the sending permissions saved by !lock. Requires Manage Channels."),
        ], note: "The bot also needs the matching Discord permissions and a role above members it moderates.",
    },
    HelpCategory {
        name: "security", summary: "Anti-spam, anti-raid, link/word filters and scam images",
        commands: &[
            ("security status", "View enabled protections and the number of loaded scam-image references."),
            ("security setup #channel", "Set the security alert channel."),
            ("security antispam on/off", "Delete spam and apply a 10-minute timeout: 6 messages in 8 seconds, 4 repeated messages in 20 seconds, or 8 user/role mentions. Staff with Manage Messages and administrators are exempt from these spam checks."),
            ("security antiraid on/off", "10 joins in 30 seconds starts a 5-minute quarantine window. New arrivals during it receive a 10-minute timeout; ongoing floods extend the window."),
            ("security blocklink <url>", "Block messages containing a link or domain."),
            ("security unblocklink <url>", "Remove a blocked link or domain."),
            ("security blockword <word>", "Block messages containing a word (substring matching)."),
            ("security unblockword <word>", "Remove a blocked word."),
            ("security exemptrole @role", "Exclude a role from security scans."),
            ("security unexemptrole @role", "Remove a role exemption."),
            ("security exemptuser @user", "Exclude a user from security scans."),
            ("security unexemptuser @user", "Remove a user exemption."),
            ("security scamdetection on/off", "Compare uploaded pictures to known scam references. Matches trigger deletion and a 7-day timeout."),
            ("security reloadimages", "Reload reference pictures and report folder/file errors."),
        ], note: "Requires Manage Server. Authorized security commands bypass scans so filters can be changed. Word/link filters and images are also checked after message edits. Anti-nuke enforcement is not implemented.",
    },
    HelpCategory {
        name: "tickets", summary: "Private support channels with open and close buttons",
        commands: &[
            ("ticket setup <category_id> @SupportRole", "Choose the ticket category and staff role. Enable Developer Mode in Discord to copy the category ID. Requires Manage Server."),
            ("ticket panel [message]", "Post an Open support ticket button in this channel. Requires Manage Server."),
            ("ticket open", "Open your private support channel. One open ticket per member."),
            ("ticket close", "Close the current ticket. Owner or support staff only. Messages remain readable; the owner cannot send."),
            ("ticket reopen", "Reopen this closed ticket. Support staff or Manage Channels required."),
            ("ticket list", "List your most recent tickets."),
            ("ticket transcript", "Export up to 500 recent messages as a text attachment. Owner or support staff only; attachment links may expire."),
            ("ticket delete", "Permanently delete this closed ticket channel. Support staff or Manage Channels required. Export a transcript first if needed."),
        ], note: "The bot needs Manage Channels, View Channels, Send Messages and Read Message History. Server administrators can also view tickets. Setup example: !ticket setup 123456789012345678 @Support",
    },
    HelpCategory {
        name: "reactionroles", summary: "Give or remove member roles using emoji reactions",
        commands: &[
            ("reactionrole panel <instructions>", "Create a bot message and show its message ID. Example: !reactionrole panel React with the emoji for your game role."),
            ("reactionrole add #channel <message_id> <emoji> @Role", "React to gain the role; remove your reaction to lose it. Supports Unicode and custom server emoji. Use a bot-authored message."),
            ("reactionrole remove <message_id> <emoji>", "Remove a mapping. Members keep roles they already received."),
            ("reactionrole list", "List up to 20 configured mappings."),
        ], note: "Setup requires Manage Roles. Both your role and the bot role must be above the assignable role. Staff, managed, @everyone and ticket-support roles are blocked. Existing reactions need to be removed and added again after setup.",
    },
    HelpCategory {
        name: "giveaways", summary: "Timed button-entry giveaways, cancellation and rerolls",
        commands: &[
            ("giveaway create <duration> <winners> <prize>", "Example: !giveaway create 1d 2 Discord Nitro. Choose 1-10 winners and a duration up to 30 days."),
            ("giveaway end <message_id>", "Draw winners immediately and update the original giveaway message."),
            ("giveaway reroll <message_id>", "Draw again after the giveaway ends, excluding all previous winners."),
            ("giveaway cancel <message_id>", "Cancel an active giveaway without drawing winners."),
        ], note: "Manage Server required. Members click Enter / leave giveaway to join or leave; each gets one entry. Saved deadlines survive restarts. Winners are drawn from saved entrants, who may have left the server since entering.",
    },
    HelpCategory {
        name: "polls", summary: "Timed polls with 2-5 options and changeable votes",
        commands: &[
            ("poll <duration> | <question> | <option 1> | <option 2> [| more]", "Example: !poll 1h | Game night? | Friday | Saturday. Requires Manage Messages. Duration up to 30 days."),
            ("poll end <message_id>", "End a poll early. Creator or Manage Server required."),
        ], note: "Click an option button to vote. Each member has one vote and may change it before closing. Votes are stored per member, so these polls are not anonymous. Results and deadlines survive restarts.",
    },
    HelpCategory {
        name: "music", summary: "Voice playback, queues and playlists",
        commands: &[
            ("join", "Join your voice channel."), ("leave", "Leave the voice channel."),
            ("play <song or URL>", "Play a song, search query or playlist."),
            ("skip", "Skip the current song."), ("pause", "Pause playback."), ("resume", "Resume playback."),
            ("stop", "Stop playback."), ("queue", "View queued tracks."),
            ("nowplaying", "Show the current song. Alias: np."),
            ("volume <1-100>", "Change volume."), ("playlist", "Manage saved playlists."),
        ], note: "Voice playback needs Connect and Speak permissions, plus FFmpeg and yt-dlp on the host.",
    },
    HelpCategory {
        name: "economy", summary: "Server currency, streaks, jobs, gathering, quests and banking",
        commands: &[
            ("balance [@user]", "View wallet, bank and total in this server. Alias: bal."),
            ("pay @user <amount|all|half>", "Transfer wallet coins to a server member. Alias: give."),
            ("daily", "Claim once per 24 hours. Claim within 48 hours to keep your streak; the first 7 streak days add a configurable bonus."),
            ("weekly", "Claim the server's weekly reward (7-day cooldown)."),
            ("monthly", "Claim the server's monthly reward (30-day cooldown)."),
            ("jobs", "List builder, chef and developer jobs."),
            ("job <builder|chef|developer>", "Choose a job. Job titles are cosmetic; work experience raises earnings for every job."),
            ("work", "Complete a shift. Every 10 shifts adds 5% to payouts, capped at 100%. Rewards/cooldowns are configurable."),
            ("fish", "Go fishing. A fishing_rod doubles rewards."),
            ("mine", "Go mining. A pickaxe doubles rewards."),
            ("hunt", "Go hunting. A hunting_bow doubles rewards."),
            ("deposit <amount|all|half>", "Move wallet coins into your bank. Bank savings are safe from robbery."),
            ("withdraw <amount|all|half>", "Withdraw bank savings into your wallet."),
            ("quests [claim]", "Daily goals: 5 work shifts (500), 5 gathering activities (500), one payment (250). Claim completed rewards once; resets at midnight UTC."),
            ("profile [@user]", "View balances, job, work experience, streak and spending statistics."),
            ("cooldowns", "See when rewards, jobs, activities and games are available again."),
            ("leaderboard", "View the server's wealth leaderboard. Alias: richest."),
            ("help shop", "See shop, purchase, resale and inventory commands."),
            ("help games", "See coinflip, slots, crime and robbery commands."),
        ], note: "Virtual coins only. Each server has its own economy. Currency, rewards, shop, games and balances can be managed on Dashboard → Economy. Use !economy for this list.",
    },
    HelpCategory {
        name: "shop", summary: "Buy tools and collectibles, sell items and view inventories",
        commands: &[
            ("shop [page]", "Browse shop listings and their item IDs. Managers add/edit items in Dashboard → Economy."),
            ("buy <item_id> [quantity]", "Buy 1-100 items. Example: !buy fishing_rod. Tools are permanent; extra copies do not stack bonuses."),
            ("sell <item_id> [quantity|all]", "Sell owned items at the server's percentage of their current shop price. Example: !sell pickaxe 1."),
            ("inventory [@user]", "View a member's items in this server."),
        ], note: "Built-in tools: fishing_rod, pickaxe, hunting_bow. A padlock is consumed to block one attempted robbery. Custom items are collectibles and do not grant Discord roles.",
    },
    HelpCategory {
        name: "games", summary: "Virtual coin wagers and optional fictional crime",
        commands: &[
            ("coinflip <heads|tails> <amount>", "50% chance. A win pays 2× the wager including the stake. A loss pays zero."),
            ("gamble <amount>", "A heads coinflip using your wager. Shares the 3-second game cooldown."),
            ("slots <amount>", "Three reels with six symbols. Three matching pays 5×; exactly one pair pays 2×; no match pays zero. Payout includes the stake."),
            ("crime", "Optional fictional heist: 45% success pays 200-800; failure fines up to 300 wallet coins. Hourly cooldown."),
            ("rob @member", "Alias: steal. Optional 30%-success wallet robbery; takes up to 20% capped at 500. Failure fines up to 200. Hourly attacker/victim cooldowns; padlocks block attempts."),
        ], note: "Games and maximum wagers are configurable in Dashboard → Economy. Crime/robbery are off by default. Coins have no real-money value.",
    },
    HelpCategory {
        name: "leveling", summary: "Server XP, leaderboards and automatic reward roles",
        commands: &[
            ("rank [@user]", "View this server's XP, level and progress. Running !rank for yourself also retries earned role rewards."),
            ("level [@user]", "View a member's level and XP to the next milestone."),
            ("levelroles", "List configured level-to-role milestones (up to 25 shown)."),
            ("xpleaderboard", "View the server's top XP members."),
        ], note: "Configure level 1 → a role, level 5 → another, and so on in Dashboard → Leveling & roles. Choose cumulative rewards or highest-only mode. XP rates, cooldowns and announcement channel are configurable. The bot needs Manage Roles and a higher role; staff roles cannot be level rewards.",
    },
    HelpCategory {
        name: "general", summary: "Help, server information, settings, verification and AI",
        commands: &[
            ("help [category]", "Show all categories or a detailed command list."), ("ping", "Check bot response time."),
            ("serverinfo", "View server information."), ("userinfo [@user]", "View member information."),
            ("botinfo", "View bot information."), ("settings", "View server settings."),
            ("verify", "Verify yourself when server verification is configured."), ("ai", "Show AI usage and settings; requires a configured AI endpoint."),
        ], note: "All commands support ! , . and ? prefixes. Per-server dashboard switches can disable commands and community buttons.",
    },
];

fn category(input: &str) -> Option<&'static HelpCategory> {
    let name = match input {
        "ticket" => "tickets",
        "reactionrole" | "roles" => "reactionroles",
        "giveaway" => "giveaways",
        "poll" => "polls",
        "mod" => "moderation",
        "info" | "server" | "ai" => "general",
        other => other,
    };
    CATEGORIES.iter().find(|c| c.name == name)
}

pub async fn execute(ctx: &Context, msg: &Message, args: &[&str]) {
    let selection = args.first().map(|s| s.to_ascii_lowercase());
    let mut embed = CreateEmbed::new()
        .title("NovaBot Help Centre")
        .color(0x5865F2);
    if let Some(selection) = selection.as_deref() {
        if let Some(category) = category(selection) {
            embed = embed
                .title(format!("NovaBot help: {}", category.name))
                .description(category.note);
            for &(usage, description) in category.commands {
                embed = embed.field(format!("!{}", usage), description, false);
            }
        } else {
            embed =
                embed.description("Unknown category. Use !help to see the available categories.");
        }
    } else {
        embed = embed.description("Use `!help <category>` for commands, examples and permissions.\nSupported prefixes: `!` `,` `.` `?`");
        for category in CATEGORIES {
            embed = embed.field(format!("!help {}", category.name), category.summary, false);
        }
    }
    embed = embed.footer(CreateEmbedFooter::new(format!(
        "Requested by {}",
        msg.author.name
    )));
    if let Err(error) = msg
        .channel_id
        .send_message(
            &ctx.http,
            CreateMessage::new()
                .embed(embed)
                .allowed_mentions(CreateAllowedMentions::new()),
        )
        .await
    {
        eprintln!("Help response: {}", error);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn help_pages_fit_discord_embed_limits() {
        assert!(CATEGORIES.len() <= 25);
        for category in CATEGORIES {
            assert!(category.commands.len() <= 25);
            let mut total = category.note.chars().count() + 150;
            for &(usage, description) in category.commands {
                assert!(usage.chars().count() + 1 <= 256);
                assert!(description.chars().count() <= 1024);
                total += usage.chars().count() + 1 + description.chars().count();
            }
            assert!(total <= 6000, "Help category too long: {}", category.name);
        }
    }
}
