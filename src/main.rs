mod ai;
mod changelog;
mod commands;
mod dashboard;
mod events;
mod leveling;
mod notifications;
mod security;
mod storage;
mod tempvoice;

use anyhow::Result;

use serenity::{
    async_trait,
    model::{
        channel::Message,
        gateway::Ready,
        guild::Member,
    },
    prelude::*,
};

use songbird::SerenityInit;
use std::env;
use std::sync::Arc;

use crate::commands::server::commands::CommandSettings;
use crate::commands::server::botinfo::BotStats;
use crate::leveling::storage as leveling_storage;
use crate::notifications::NotificationManager;
use crate::security::SecurityManager;

use std::time::SystemTime;

struct Handler;

#[async_trait]
impl EventHandler for Handler {
    async fn interaction_create(&self, ctx: Context, interaction: serenity::all::Interaction) {
        commands::community::interaction(&ctx, interaction).await;
    }

    async fn reaction_add(&self, ctx: Context, reaction: serenity::all::Reaction) {
        commands::community::reaction(&ctx, reaction, true).await;
    }

    async fn reaction_remove(&self, ctx: Context, reaction: serenity::all::Reaction) {
        commands::community::reaction(&ctx, reaction, false).await;
    }
    async fn ready(&self, ctx: Context, ready: Ready) {
        println!("=================================");
        println!("Discord bot is connected!");
        println!("Logged in as: {}", ready.user.name);
        println!("Bot is ready.");
        println!("=================================");

        // Announce changelog updates to configured channels (once per version).
        let http = ctx.http.clone();
        tokio::spawn(async move {
            changelog::announce_updates(&http).await;
        });
    }

    async fn guild_member_addition(&self, ctx: Context, member: Member) {
        if let Err(error) = security::handler::handle_member_join(&ctx, &member).await {
            eprintln!("Security join handler error: {error:#}");
        }
        events::greeting::member_joined(&ctx, &member).await;
    }

    async fn voice_state_update(
        &self,
        ctx: Context,
        _old: Option<serenity::model::voice::VoiceState>,
        new: serenity::model::voice::VoiceState,
    ) {
        tempvoice::handle_voice_state(&ctx, _old.as_ref(), &new).await;
    }

    async fn message(&self, ctx: Context, msg: Message) {
        if msg.author.bot {
            return;
        }

        match security::handler::handle_message(&ctx, &msg).await {
            Ok(true) => return,
            Ok(false) => (),
            Err(error) => eprintln!("Security handler error: {error:#}"),
        }

        // Award XP for messages
        if let Some(_guild_id) = msg.guild_id {
            let user_id = msg.author.id.get();
            let mut user_data = leveling_storage::load_user(user_id);

            // Check cooldown (1 minute between XP gains)
            let now = chrono::Utc::now().timestamp();
            if let Some(last_gain) = user_data.last_xp_gain {
                if now - last_gain >= 60 {
                    // Award 10-25 XP per message
                    let xp_gain = (rand::random::<u64>() % 16) + 10;
                    user_data.xp += xp_gain;
                    user_data.messages += 1;
                    user_data.last_xp_gain = Some(now);

                    // Check for level up
                    let old_level = leveling_storage::level_from_xp(user_data.xp - xp_gain);
                    let new_level = leveling_storage::level_from_xp(user_data.xp);

                    leveling_storage::save_user(user_id, &user_data);

                    if new_level > old_level {
                        let _ = msg.channel_id.say(
                            &ctx.http,
                            format!("🎉 <@{}> leveled up to **Level {}**!", user_id, new_level),
                        ).await;
                    }
                }
            } else {
                // First message - award XP
                let xp_gain = (rand::random::<u64>() % 16) + 10;
                user_data.xp += xp_gain;
                user_data.messages += 1;
                user_data.last_xp_gain = Some(now);
                leveling_storage::save_user(user_id, &user_data);
            }
        }

        let prefixes = ["!", ",", ".", "?"];

        let prefix = match prefixes
            .iter()
            .find(|prefix| msg.content.starts_with(**prefix))
        {
            Some(prefix) => *prefix,
            None => {
                // Handle mentions and ordinary messages in the AI channel.
                ai::handle_message(&ctx, &msg).await;
                return;
            }
        };

        let command_content = msg.content[prefix.len()..].trim();

        if command_content.is_empty() {
            return;
        }

        let mut parts = command_content.split_whitespace();

        let command_name = match parts.next() {
            Some(command) => command.to_lowercase(),
            None => return,
        };

        let args: Vec<&str> = parts.collect();

        println!(
            "Command received: {}{} | Server: {:?} | User: {}",
            prefix,
            command_name,
            msg.guild_id,
            msg.author.name
        );

        // Check whether this command is enabled for this server.
        if let Some(guild_id) = msg.guild_id {
            let settings = CommandSettings::load(guild_id.get());

            if !settings.is_enabled(&command_name) {
                let _ = msg
                    .channel_id
                    .say(
                        &ctx.http,
                        format!(
                            "❌ The `{}{}` command has been disabled on this server.",
                            prefix, command_name
                        ),
                    )
                    .await;

                return;
            }
        }

        let _economy_transaction = if matches!(
            command_name.as_str(),
            "pay" | "daily" | "work" | "deposit" | "withdraw" | "gamble" | "give" | "steal"
            | "buy" | "sell" | "use" | "quest"
        ) {
            Some(commands::economy::storage::TRANSACTIONS.lock().await)
        } else {
            None
        };

        match command_name.as_str() {
            // AI
            "ai" => {
                ai::execute_command(&ctx, &msg, &args).await;
            }

            // Moderation
            "ban" => {
                commands::moderation::ban::execute(&ctx, &msg, &args).await;
            }
            "kick" => {
                commands::moderation::kick::execute(&ctx, &msg, &args).await;
            }
            "unban" => {
                commands::moderation::unban::execute(&ctx, &msg, &args).await;
            }
            "warn" => {
                commands::moderation::warn::execute(&ctx, &msg, &args).await;
            }
            "warnings" => {
                commands::moderation::warnings::execute(&ctx, &msg, &args).await;
            }

            // Server
            "help" => {
                commands::server::help::execute(&ctx, &msg, &args).await;
            }
            "ping" => {
                commands::server::ping::execute(&ctx, &msg, &args).await;
            }
            "serverinfo" | "server-info" => {
                commands::server::serverinfo::execute(&ctx, &msg, &args).await;
            }
            "userinfo" | "user-info" => {
                commands::server::userinfo::execute(&ctx, &msg, &args).await;
            }
            "avatar" => {
                commands::server::avatar::execute(&ctx, &msg, &args).await;
            }
            "botinfo" | "bot-info" => {
                commands::server::botinfo::execute(&ctx, &msg, &args).await;
            }
            "settings" => {
                commands::server::settings::execute(&ctx, &msg, &args).await;
            }
            "verify" => {
                commands::server::verify::execute(&ctx, &msg, &args).await;
            }

            // Fun
            "roll" => {
                commands::fun::roll(&ctx, &msg, &args).await;
            }
            "coinflip" => {
                commands::fun::coinflip(&ctx, &msg).await;
            }

            // Automod
            "automod" => {
                if let Some(guild_id) = msg.guild_id {
                    let settings = CommandSettings::load(guild_id.get());
                    if settings.is_enabled("automod") {
                        if let Err(error) = security::automod::execute(&ctx, &msg, &args).await {
                            commands::community::Invocation::new(&ctx, &msg, &args).report_error(error).await;
                        }
                    } else {
                        let _ = msg
                            .channel_id
                            .say(
                                &ctx.http,
                                format!(
                                    "❌ The `{}{}` command has been disabled on this server.",
                                    prefix, command_name
                                ),
                            )
                            .await;
                    }
                } else if let Err(error) = security::automod::execute(&ctx, &msg, &args).await {
                    commands::community::Invocation::new(&ctx, &msg, &args).report_error(error).await;
                }
            }

            // Security
            "security" => {
                if let Some(guild_id) = msg.guild_id {
                    let settings = CommandSettings::load(guild_id.get());
                    if settings.is_enabled("security") {
                        if let Err(error) = security::commands::execute(&ctx, &msg, &args).await {
                            commands::community::Invocation::new(&ctx, &msg, &args).report_error(error).await;
                        }
                    } else {
                        let _ = msg
                            .channel_id
                            .say(
                                &ctx.http,
                                format!(
                                    "❌ The `{}{}` command has been disabled on this server.",
                                    prefix, command_name
                                ),
                            )
                            .await;
                    }
                } else if let Err(error) = security::commands::execute(&ctx, &msg, &args).await {
                    commands::community::Invocation::new(&ctx, &msg, &args).report_error(error).await;
                }
            }

            // Music
            "join" => {
                commands::music::join::execute(&ctx, &msg, &args).await;
            }
            "leave" => {
                commands::music::leave::execute(&ctx, &msg, &args).await;
            }
            "play" => {
                commands::music::play::execute(&ctx, &msg, &args).await;
            }
            "skip" => {
                commands::music::skip::execute(&ctx, &msg, &args).await;
            }
            "pause" => {
                commands::music::pause::execute(&ctx, &msg, &args).await;
            }
            "resume" => {
                commands::music::resume::execute(&ctx, &msg, &args).await;
            }
            "stop" => {
                commands::music::stop::execute(&ctx, &msg, &args).await;
            }
            "queue" => {
                commands::music::queue::execute(&ctx, &msg, &args).await;
            }
            "nowplaying" | "now-playing" | "np" => {
                commands::music::nowplaying::execute(&ctx, &msg, &args).await;
            }
            "volume" | "vol" => {
                commands::music::volume::execute(&ctx, &msg, &args).await;
            }
            "playlist" => {
                commands::music::playlist::execute(&ctx, &msg, &args).await;
            }

            // Temp voice channels
            "tempvoice" | "temp-voice" => {
                tempvoice::command(&ctx, &msg, &args).await;
            }

            // Changelog
            "changelog" | "updates" | "patchnotes" => {
                if let Some(guild_id) = msg.guild_id {
                    let settings = CommandSettings::load(guild_id.get());
                    if settings.is_enabled("changelog") {
                        changelog::command(&ctx, &msg, &args).await;
                    } else {
                        let _ = msg
                            .channel_id
                            .say(
                                &ctx.http,
                                format!(
                                    "❌ The `{}{}` command has been disabled on this server.",
                                    prefix, command_name
                                ),
                            )
                            .await;
                    }
                } else {
                    changelog::command(&ctx, &msg, &args).await;
                }
            }

            // Economy
            "balance" | "bal" => {
                commands::economy::balance::execute(&ctx, &msg, &args).await;
            }
            "pay" => {
                commands::economy::pay::execute(&ctx, &msg, &args).await;
            }
            "daily" => {
                commands::economy::daily::execute(&ctx, &msg, &args).await;
            }
            "work" => {
                commands::economy::work::execute(&ctx, &msg, &args).await;
            }
            "deposit" => {
                commands::economy::deposit::execute(&ctx, &msg, &args).await;
            }
            "withdraw" => {
                commands::economy::withdraw::execute(&ctx, &msg, &args).await;
            }
            "leaderboard" | "richest" => {
                commands::economy::leaderboard::execute(&ctx, &msg, &args).await;
            }
            "gamble" => {
                commands::economy::gamble::execute(&ctx, &msg, &args).await;
            }
            "give" => {
                commands::economy::give::execute(&ctx, &msg, &args).await;
            }
            "steal" => {
                commands::economy::steal::execute(&ctx, &msg, &args).await;
            }

            // Leveling
            "rank" => {
                if let Some(guild_id) = msg.guild_id {
                    let settings = CommandSettings::load(guild_id.get());
                    if settings.is_enabled("rank") {
                        leveling::commands::execute_rank(&ctx, &msg, &args).await;
                    } else {
                        let _ = msg
                            .channel_id
                            .say(
                                &ctx.http,
                                format!(
                                    "❌ The `{}{}` command has been disabled on this server.",
                                    prefix, command_name
                                ),
                            )
                            .await;
                    }
                } else {
                    leveling::commands::execute_rank(&ctx, &msg, &args).await;
                }
            }
            "level" => {
                if let Some(guild_id) = msg.guild_id {
                    let settings = CommandSettings::load(guild_id.get());
                    if settings.is_enabled("level") {
                        leveling::commands::execute_level(&ctx, &msg, &args).await;
                    } else {
                        let _ = msg
                            .channel_id
                            .say(
                                &ctx.http,
                                format!(
                                    "❌ The `{}{}` command has been disabled on this server.",
                                    prefix, command_name
                                ),
                            )
                            .await;
                    }
                } else {
                    leveling::commands::execute_level(&ctx, &msg, &args).await;
                }
            }
            "xpleaderboard" => {
                if let Some(guild_id) = msg.guild_id {
                    let settings = CommandSettings::load(guild_id.get());
                    if settings.is_enabled("xpleaderboard") {
                        leveling::commands::execute_xpleaderboard(&ctx, &msg, &args).await;
                    } else {
                        let _ = msg
                            .channel_id
                            .say(
                                &ctx.http,
                                format!(
                                    "❌ The `{}{}` command has been disabled on this server.",
                                    prefix, command_name
                                ),
                            )
                            .await;
                    }
                } else {
                    leveling::commands::execute_xpleaderboard(&ctx, &msg, &args).await;
                }
            }

            "economy" => {
                commands::server::help::execute(&ctx, &msg, &["economy"]).await;
            }

            _ => {
                commands::community::dispatch(&ctx, &msg, &command_name, &args).await;
            }
        }
    }
}

fn main() -> Result<()> {
    println!("Starting bot...");

    dotenv::dotenv().ok();

    if env::args().nth(1).as_deref() == Some("--check-scam-images") {
        let count = SecurityManager::new().load_reference_images()?;
        anyhow::ensure!(count > 0, "No usable scam reference images were loaded.");
        println!("{count} distinct scam reference image hash(es) ready.");
        return Ok(());
    }

    let token = env::var("DISCORD_TOKEN")
        .expect("DISCORD_TOKEN environment variable is not set.");

    let intents = GatewayIntents::GUILDS
        | GatewayIntents::GUILD_MESSAGES
        | GatewayIntents::GUILD_MESSAGE_REACTIONS
        | GatewayIntents::DIRECT_MESSAGES
        | GatewayIntents::MESSAGE_CONTENT
        | GatewayIntents::GUILD_MEMBERS
        | GatewayIntents::GUILD_VOICE_STATES;

    // Load security images in blocking context before async runtime
    let security_manager = Arc::new(SecurityManager::new());
    if let Err(error) = security_manager.load_reference_images() {
        eprintln!("Could not load scam reference images: {error:#}");
    }

    // Track bot start time for uptime
    let bot_stats = Arc::new(BotStats {
        start_time: SystemTime::now(),
    });

    tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()?
        .block_on(async move {
            tokio::spawn(async {
                if let Err(error) = dashboard::start().await {
                    eprintln!("Dashboard error: {:?}", error);
                }
            });

            let mut client = Client::builder(&token, intents)
                .event_handler(Handler)
                .register_songbird()
                .await?;

            // 24/7 radio: keep voice channels playing the configured
            // playlist whenever their queue runs dry.
            if let Ok(playlist_url) = env::var("RADIO_PLAYLIST_URL") {
                if !playlist_url.trim().is_empty() {
                    if let Some(voice) = client
                        .data
                        .read()
                        .await
                        .get::<songbird::SongbirdKey>()
                        .cloned()
                    {
                        println!("Radio playlist configured: {playlist_url}");
                        tokio::spawn(commands::music::radio::run(voice, playlist_url));
                    }
                }
            }

            let notification_manager = NotificationManager::new();
            let notification_manager_clone = notification_manager.clone();
            let notification_manager_clone2 = notification_manager.clone();

            let http = client.http.clone();
            tokio::spawn(commands::community::run_jobs(http.clone()));
            tokio::spawn(async move {
                notification_manager.start(http).await;
            });

            tokio::spawn(async move {
                let mut interval = tokio::time::interval(std::time::Duration::from_secs(300));
                loop {
                    interval.tick().await;
                    let guilds: Vec<u64> = notification_manager_clone.settings.read().await.keys().copied().collect();
                    for guild_id in guilds {
                        notification_manager_clone.load_settings(guild_id).await;
                    }
                }
            });

            tokio::spawn(async move {
                let mut interval = tokio::time::interval(std::time::Duration::from_secs(3600));
                loop {
                    interval.tick().await;
                    notification_manager_clone2.duplicate_tracker.cleanup_old_entries().await;
                }
            });

            // Insert security manager and bot stats into client data
            {
                let mut data = client.data.write().await;
                data.insert::<SecurityManager>(security_manager.clone());
                data.insert::<BotStats>(bot_stats);
            }

            println!("Connecting to Discord...");

            if let Err(error) = client.start().await {
                eprintln!("Discord client error: {:?}", error);
            }

            Ok::<(), anyhow::Error>(())
        })
}
