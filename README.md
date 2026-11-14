# 🤖 NovaBot — Rust Discord Bot

A feature-rich Discord bot built with **Rust**, Serenity, and Songbird. NovaBot brings moderation, music playback, server utilities, economy features, and customisation together in one bot.

## Start scripts and GitHub uploads

On Windows, double-click `start.bat`. On Ubuntu, run `bash start.sh` from the
project folder. Both scripts switch to their own directory, build the latest
release with Cargo, and start the bot. Rust/Cargo must be installed. If `.env` is
missing and `DISCORD_TOKEN` is not set, they create `.env` from `env.example` and
ask you to fill in your token before running again. Music also needs FFmpeg and
yt-dlp installed. Arguments are passed to the bot, for example:

```bash
bash start.sh --check-images /servers/novabot/target/debug/scam_images
```

To upload changes on Windows, run `github-upload.bat`. On Ubuntu, run:

```bash
bash github-upload.sh
```

The default repository is `https://github.com/sootypage/novabot`. The upload scripts
use an existing origin remote when present; you can also supply a repository URL
as the first argument and a commit message as the second argument. They stage all
project changes, commit them, and push the current branch. They never force-push.
If GitHub already has different commits, the push stops so you can reconcile the
histories. Git must be installed and authenticated to your GitHub account. Use SSH
keys, Git Credential Manager, or `gh auth login` and `gh auth setup-git`; do not
put access tokens in the scripts or repository URLs. Configure your Git name and
email before the first upload if needed:

```bash
git config --global user.name "Your Name"
git config --global user.email "you@example.com"
```

Uploads exclude `.env` and its variants, runtime `storage/`, private key files,
logs, source backups, and compiled `target/` files. `env.example` is included so
you can configure a new Ubuntu installation. Reference pictures in a project-root
`scam_images/` folder are included. If that folder does not exist, the upload script
copies pictures from `target/debug/scam_images` (or `target/release/scam_images`)
into it before uploading. The original pictures are kept. Later uploads use the
project-root folder, so add new reference pictures there. No `.env` is sourced as
shell code by these scripts.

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

The economy now includes configurable rewards, daily streaks, weekly/monthly
claims, jobs and experience, fishing/mining/hunting, a shop and inventories,
resale, quests, profiles, cooldowns, coinflip and slots. The dashboard has real
statistics, shop management and audited balance adjustments. Server balances and
leaderboards now use the same saved data. See [economy and leveling setup](docs/ECONOMY_LEVELING.md).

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

NovaBot now includes private support tickets with buttons and transcript exports,
emoji reaction roles, timed giveaways with rerolls, timed button polls, anti-spam,
anti-raid, timeout commands and channel locks. New features have per-server
dashboard switches and saved state across restarts.

Start with `!help`, or use `!help tickets`, `!help reactionroles`, `!help giveaways`,
`!help polls`, `!help moderation`, and `!help security`. Read the
[setup guide and command examples](docs/COMMUNITY.md) for permissions and configuration.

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

Level reward roles can now be configured in **Dashboard → Leveling & roles**.
Add level/role milestones, choose cumulative or highest-only rewards, and adjust
XP rates, cooldowns and announcements. Use `!help leveling` for commands.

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
## Scam image detection on Ubuntu

The scanner compares uploads with known scam reference images. It does not recognise
new scams without reference images, and visually similar images can match.

Put your reference PNG, JPEG, WebP, GIF or BMP files in `scam_images/` in the working
directory, or set an explicit absolute path in `.env`:

```dotenv
SCAM_IMAGES_DIR=/opt/novabot/scam_images
```

Uppercase file extensions and subfolders are supported. The bot also checks beside
the executable when no working-directory folder exists. For systemd, set
`WorkingDirectory=/opt/novabot` and `EnvironmentFile=/opt/novabot/.env` in your service
so both settings and the image path are available. The service user needs read
access to the image folder and write access to storage beside the executable.
Images are decoded by Rust; no desktop or external image viewer is required.

Build with `cargo build --release` and restart your bot service. Run
`!security reloadimages` after adding images. The command requires **Manage Server**
and reports how many images loaded and failed, plus the folder being used. Check
startup output if the count is zero. A failed reload keeps the previous references;
a successful reload replaces them, including references for removed files.

Reference files and uploads are limited to 10 MiB and 8192 pixels per dimension.
Animated images are compared using the decoded first frame. On a match, NovaBot
attempts to delete the message and time out the sender for seven days. Grant
**Manage Messages** and **Moderate Members**, with the bot role above the sender.
Use `!security setup #channel` for action logs. Logs report failed actions and a
missing log channel does not stop enforcement. Word/link filters continue working
when `!security scamdetection off` is set.

### Diagnose “no pictures found”

From the Ubuntu project directory, rebuild the executable and test your actual
picture folder without connecting to Discord (replace the example folder):

```bash
cargo build --release
./target/release/discord-bot --check-images /full/path/to/your/scam_images
```

This prints the absolute directory, readable picture count and individual file
errors. It exits with an error if no pictures loaded. Pictures must exist on the
Ubuntu machine; files on your Windows PC are not copied by compiling the bot.
Missing or incorrect file extensions are detected from the image contents.
JFIF, TIFF and other formats supported by the Rust decoder are also accepted.
When no explicit path is configured, the bot also searches up from its executable
through the Cargo build directories to find the project's `scam_images` folder.

After the check succeeds, set `SCAM_IMAGES_DIR` to that same absolute folder in
the environment used by your bot service, restart the service with the rebuilt
executable, and run `!security reloadimages`.

For the Ubuntu deployment with pictures in `/servers/novabot/target/debug/scam_images`,
set this in `/servers/novabot/.env` (or the service's environment):

```dotenv
SCAM_IMAGES_DIR=/servers/novabot/target/debug/scam_images
```

The automatic search also checks `target/debug/scam_images` and
`target/release/scam_images` under the project directory. An explicit
`SCAM_IMAGES_DIR` always takes priority.
