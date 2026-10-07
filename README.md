# Discord Bot - Rust

A comprehensive all-in-one Discord bot written in Rust with support for multiple command prefixes, flexible storage options, and extensive feature set.

## Features

- **Multiple Command Prefixes**: Supports `!`, `,`, `.`, and `?` as command prefixes
- **Flexible Storage**: 
  - JSON file storage (default)
  - SQLite database support (optional feature)
- **Thread-Safe**: Uses async/await with proper concurrency handling
- **Easy Configuration**: Environment variable based configuration
- **Moderation Tools**: Kick, ban, mute, warn, and user management
- **Ticket System**: Create tickets with dropdown support and transcript generation
- **Fun Commands**: 8ball, roll dice, coinflip, rate, hug, slap
- **Utility Commands**: Avatar, userinfo, serverinfo, message clearing
- **Economy System**: Balance, daily rewards, give coins, leaderboard
- **Leveling System**: XP tracking, ranks, and user progression
- **Admin Commands**: Role management, bot setup configuration

## Installation

### Prerequisites

- Rust (latest stable version)
- Discord Bot Token (get one from [Discord Developer Portal](https://discord.com/developers/applications))

### Setup

1. Clone or download this project
2. Copy `.env.example` to `.env`:
   ```bash
   cp .env.example .env
   ```

3. Edit `.env` and add your Discord bot token:
   ```
   DISCORD_TOKEN=your_actual_bot_token_here
   ```

### Running with JSON Storage (Default)

```bash
cargo run
```

### Running with Database Storage

To use SQLite database instead of JSON files:

```bash
cargo run --features database
```

The bot will create a `bot_data.db` SQLite file automatically.

## Commands

The bot responds to commands prefixed with `!`, `,`, `.`, or `?`.

### 📋 Basic Commands
- `ping` - Check if the bot is responsive
- `help` - Show help message with all commands
- `prefix` - Show current prefix being used

### 💾 Storage Commands
- `set <key> <value>` - Store a key-value pair
- `get <key>` - Retrieve a value by key
- `delete <key>` - Delete a key-value pair

### 🔨 Moderation Commands
- `kick <user> [reason]` - Kick a user from the server
- `ban <user> [reason]` - Ban a user from the server
- `mute <user> [reason]` - Mute a user (requires "Muted" role)
- `unmute <user>` - Unmute a user
- `warn <user> <reason>` - Warn a user
- `warnings <user>` - Show user warnings

### 🛠️ Utility Commands
- `avatar [user]` - Get user avatar URL
- `userinfo [user]` - Get detailed user information
- `serverinfo` - Get server information
- `clear <amount>` - Clear messages (up to 100)

### 🎮 Fun Commands
- `8ball <question>` - Ask the magic 8-ball a question
- `roll [max]` - Roll a dice (default 6)
- `coinflip` - Flip a coin (heads/tails)
- `rate <thing>` - Rate something from 1-10
- `hug [user]` - Hug someone
- `slap [user]` - Slap someone

### 🎫 Ticket System
- `ticket create` - Create a new ticket channel
- `ticket setup` - Setup a ticket panel
- `close` - Close the current ticket (ticket channels only)
- `transcript` - Generate ticket transcript (ticket channels only)

### 💰 Economy Commands
- `balance [user]` - Check user's coin balance
- `daily` - Claim daily reward
- `give <user> <amount>` - Give coins to another user
- `leaderboard` - Show economy leaderboard

### ⭐ Leveling Commands
- `rank [user]` - Show user's rank and level
- `xp [user]` - Show user's XP

### 👑 Admin Commands
- `role <user> <role>` - Give or remove a role from user
- `setup <type>` - Setup bot features (welcome/tickets/economy)

### Examples

```
!ping
,help
.set mykey myvalue
.get mykey
.kick @user Bad behavior
.ban @user Spamming
.8ball Will I win the lottery?
.roll 20
.ticket create
.close
.balance
.rank @user
.role @user Moderator
```

## Storage

### JSON Storage (Default)

- Data is stored in `bot_data.json`
- Automatic saving on changes
- Human-readable format

### Database Storage

- Requires `--features database` flag
- Uses SQLite by default
- More scalable for larger datasets
- Includes dedicated tables for tickets, warnings, levels, and economy
- Configure with `DATABASE_URL` environment variable

## Development

### Project Structure

```
src/
├── main.rs              - Main bot entry point and command dispatch
├── storage.rs           - Storage abstraction (JSON/SQLite)
└── commands/
    ├── mod.rs           - Command trait definition
    ├── moderation/      - Moderation commands (kick, ban, mute, etc.)
    ├── economy/         - Economy commands (balance, daily, gamble, etc.)
    ├── fun/             - Fun commands (8ball, roll, coinflip, etc.)
    ├── utility/         - Utility commands (avatar, userinfo, clear, etc.)
    ├── tickets/         - Ticket system commands
    ├── leveling/        - Leveling commands (rank, xp)
    ├── admin/           - Admin commands (role, setup, poll, etc.)
    ├── social/          - Social commands (profile, rep, love, ship)
    └── custom/          - Custom command system
```

### Adding New Commands

To add a new command:

1. Choose the appropriate category folder under `src/commands/`
2. Create a new command struct (e.g., `pub struct NewCommand;`)
3. Implement the `Command` trait with `#[async_trait]` attribute
4. Register the command in `src/main.rs` in the command dispatch match statement
5. Update the help text if needed
6. Test the command functionality

Example:
```rust
// In src/commands/fun/fun.rs
pub struct NewCommand;

#[async_trait]
impl Command for NewCommand {
    async fn execute(&self, ctx: Context, msg: Message, args: Vec<&str>, _storage: Arc<Mutex<Storage>>) {
        // Command implementation
    }
}
```

### Database Schema (when using database feature)

The database includes these tables:
- `bot_data` - General key-value storage
- `tickets` - Ticket information
- `warnings` - User warnings
- `levels` - User XP and levels
- `economy` - User coin balances

### Testing

The bot can be tested by:
1. Running it with `cargo run`
2. Inviting it to a test Discord server
3. Sending commands with supported prefixes
4. Creating tickets and testing moderation features

## Troubleshooting

- **Bot doesn't respond**: Check that the bot token is correct and the bot has proper permissions
- **Storage errors**: Ensure the bot has write permissions in its directory
- **Database errors**: Make sure the `database` feature is enabled when using database storage
- **Permission errors**: Ensure the bot has the necessary Discord permissions (Manage Channels, Manage Roles, Kick/Ban members, etc.)
- **Ticket system**: Create a "Muted" role first for mute commands to work properly

## Required Discord Permissions

For full functionality, the bot needs:
- View Channels
- Send Messages
- Read Message History
- Manage Channels (for ticket system)
- Manage Roles (for role commands)
- Kick Members
- Ban Members
- Manage Messages (for clear command)

## License

This project is open source and available for modification.