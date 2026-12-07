# 🤖 NovaBot — Rust Discord Bot

A feature-rich Discord bot built with **Rust**, Serenity, and Songbird. NovaBot brings moderation, music playback, server utilities, economy features, and customisation together in one bot.

## ✨ Features

- **Multiple Command Prefixes** — Supports `!`, `,`, `.` and `?`.
- **Moderation System** — Ban, kick, unban, warnings, message clearing, and moderation utilities.
- **Moderation Logs** — Rich Discord embeds for moderation actions, with support for reasons, moderators, targets, and additional details.
- **Music System** — Join and leave voice channels, play music, manage queues, skip tracks, pause and resume playback, and control volume.
- **YouTube Playlists** — Queue multiple songs from a playlist link.
- **Rich Embeds** — Formatted help menus, bot information, server information, user information, and moderation logs.
- **Welcome Messages** — Customisable join messages with placeholders for usernames, mentions, server names, and member counts.
- **Verification Announcements** — Configurable verification messages for new members.
- **Server Configuration** — Per-server settings stored in JSON files.
- **Economy System** — Balance checks, payments, daily rewards, work, deposits, withdrawals, and leaderboards.
- **Persistent Storage** — Store server settings and other bot data between restarts.
- **Dashboard** — Web dashboard development for server configuration and Discord login.
- **Async Architecture** — Built with Rust's async ecosystem for responsive bot operation.

## 📋 Commands

Commands may be used with any supported prefix.

### ℹ️ General & Information

| Command | Description |
|---|---|
| `!help` | Display the command help menu |
| `!ping` | Check bot response time |
| `!botinfo` | Display bot information |
| `!serverinfo` | Display server information |
| `!userinfo [@user]` | Display user information |
| `!avatar [@user]` | Display a user's avatar |
| `!settings` | View server settings |

### 🎲 Fun

| Command | Description |
|---|---|
| `!roll [sides]` | Roll a die with 2 to 100 sides (default 6) |
| `!coinflip` | Flip a coin |

### 🛡️ Moderation

| Command | Description |
|---|---|
| `!ban <user> [reason]` | Ban a member |
| `!kick <user> [reason]` | Kick a member |
| `!unban <user_id>` | Unban a user |
| `!warn <user> <reason>` | Warn a member |
| `!warnings <user>` | View a member's warnings |
| `!clear <amount>` | Bulk-delete messages |
| `!slowmode <seconds>` | Configure channel slowmode |

Moderation logging can record actions such as bans, kicks, warnings, and message clears when logging is enabled and configured.

### 🎵 Music

| Command | Description |
|---|---|
| `!join` | Join your voice channel |
| `!leave` | Leave the voice channel |
| `!play <song or URL>` | Play a song or search for music |
| `!play <playlist URL>` | Add playlist tracks to the queue |
| `!skip` | Skip the current track |
| `!pause` | Pause playback |
| `!resume` | Resume playback |
| `!stop` | Stop playback |
| `!queue` | Display queued tracks |
| `!nowplaying` | Display the current track |
| `!volume <1-100>` | Change playback volume |
| `!playlist` | Manage saved playlists |

**Music requirements:** Voice playback uses Songbird. Music extraction may require a working `yt-dlp` installation and FFmpeg. External streaming services may change their requirements or restrict playback.

### 💰 Economy

| Command | Description |
|---|---|
| `!balance [@user]` | View wallet and bank balances |
| `!pay @user <amount>` | Pay another member |
| `!daily` | Claim a daily reward |
| `!work` | Earn money by working |
| `!deposit <amount\|all>` | Deposit money into your bank |
| `!withdraw <amount\|all>` | Withdraw money from your bank |
| `!leaderboard` | View the richest members |
| `!economy` | Display economy commands |

### 🎫 Tickets & Additional Features

Ticketing, leveling, fun commands, role management, and other extensions can be documented here as they are implemented and registered in the current bot build.

## 🚀 Installation

### Prerequisites

- Rust and Cargo — install through [rustup](https://rustup.rs/).
- A Discord application and bot token from the [Discord Developer Portal](https://discord.com/developers/applications).
- FFmpeg and `yt-dlp` for music playback.
- Git, if cloning the repository.

### 1. Download the project

Clone the repository or download its source code, then open a terminal in the project directory.

```powershell
cd "path\to\novabot"
```

### 2. Configure environment variables

Create a `.env` file in the project root and add your bot token:

```dotenv
DISCORD_TOKEN=your_actual_bot_token_here
```

Keep your token private. Never commit your `.env` file to a public repository.

### 3. Enable Discord intents

In the Discord Developer Portal, enable the privileged intents required by your implementation, such as **Message Content Intent** and **Server Members Intent** if your commands and join events need them.

### 4. Run NovaBot

```powershell
cargo run
```

To compile without starting the bot:

```powershell
cargo build
```

## ⚙️ Configuration & Storage

### Community commands

Open !help moderation, !help tickets, !help roles, !help events, !help games, !help economy, or !help staff in Discord for command usage.

- Run !ticket setup @staff-role before opening tickets or submitting reports. Ticket transcripts are sent by DM to staff and include up to 1,000 surviving messages and attachment filenames.
- Use DMs for private reports and appeals. Send NovaBot !report server <server ID> <user ID> <reason> or !appeal server <server ID> <case> <message>. Staff review these with !report inbox.
- Configure !rules set #channel and use !reactionrole add #channel <message ID> <emoji> @role to publish an opt-in role. Place NovaBot's role above the roles it assigns.
- Use !event create <name> | <YYYY-MM-DDTHH:MM> [region/city] to post an event. Members RSVP with the button on the event post. Dates use the supplied time zone, the author's saved time zone, or UTC.
- Configure a dedicated role with !quarantine setup @role. Quarantine applies a 24-hour Discord timeout and uses the role to mark the member for review. Staff use !quarantine release @user to remove the role.
- Keep the bot running to deliver private reminders and expire temporary bans. Pending jobs are saved across restarts. Active game rounds last 15 minutes and are kept in memory.

### Scam reference images on Ubuntu

Keep the repository's scam_images/ directory with the deployed project. NovaBot also checks beside its executable. Set SCAM_IMAGES_DIR in .env to use an absolute directory for a standalone binary or service. Copy the JPEG, PNG, or WebP references there, then run !security reloadimages and !security status in Discord to see the loaded reference count.

For an offline check on the server, run:

    bash start.sh -- --check-scam-images

NovaBot uses server-specific JSON settings for features such as welcome messages, verification announcements, and moderation logging.

Depending on the configured storage implementation, data may be saved in JSON files or another supported backend.

### Welcome message placeholders

Welcome and verification messages support these placeholders:

| Placeholder | Meaning |
|---|---|
| `{user}` | Mention of the joining member |
| `{username}` | Member's username |
| `{server}` | Server name |
| `{member_count}` | Approximate server member count |

### Moderation logging

Configure the logging channel and enable logging in the server settings. NovaBot can send formatted embeds containing the action, moderator, target, reason, channel, timestamp, and extra details when supplied by the command.

## 🔐 Discord Permissions

Grant NovaBot only the permissions needed for the features you enable.

Common permissions include:

- View Channels
- Send Messages
- Embed Links
- Read Message History
- Manage Messages
- Kick Members
- Ban Members
- Moderate Members, if using Discord timeouts
- Connect and Speak, for music
- Manage Channels, for ticket systems
- Manage Roles, for role management

Additional permissions or gateway intents may be required for specific commands.

## 🧰 Technology Stack

- **Rust** — Main programming language
- **Serenity** — Discord API library
- **Songbird** — Voice and audio playback
- **Tokio** — Asynchronous runtime
- **Serde / JSON** — Data serialisation and storage
- **FFmpeg / yt-dlp** — Audio processing and media extraction

## 🗂️ Project Structure

The current project is organised into modules for commands, events, storage, and dashboard functionality. Exact file names may vary as the project develops.

```text
src/
├── main.rs
├── commands/
│   ├── moderation/
│   ├── music/
│   └── server/
├── dashboard/
├── events/
└── storage/
```

## 🛠️ Troubleshooting

**Bot doesn't respond**
- Check `DISCORD_TOKEN` in `.env`.
- Confirm the bot is online and invited to the server.
- Check the enabled intents and command prefixes.

**Music doesn't play**
- Verify that FFmpeg and `yt-dlp` are available to the bot process.
- Check the terminal for Songbird playback errors.
- Some YouTube URLs or audio streams may fail because of external service restrictions.

**Embeds don't appear**
- Ensure NovaBot has the **Embed Links** permission in the target channel.

**Moderation logs don't appear**
- Make sure logging is enabled and a valid logging channel is configured.
- Ensure the bot can view the channel and send embeds.

**Storage errors**
- Check that NovaBot can write to its data directory.
- Inspect the terminal output for JSON parsing or file permission errors.

## 🔒 Security

- Keep bot tokens and credentials private.
- Use environment variables for secrets.
- Check moderator permissions before executing moderation actions.
- Avoid logging sensitive credentials or private information.

## 📜 License

Add your chosen licence here, such as MIT, Apache-2.0, or a proprietary licence, depending on how you want others to use and distribute NovaBot.

---

**NovaBot** — A Rust-powered Discord bot for communities, moderation, music, and server management.
