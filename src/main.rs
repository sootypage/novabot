mod ai;
mod commands;
mod community;
mod dashboard;
mod events;
mod leveling;
mod notifications;
mod security;
mod storage;

use anyhow::Result;

use serenity::{
    async_trait,
    model::{channel::Message, gateway::Ready, guild::Member},
    prelude::*,
};

use songbird::SerenityInit;
use std::env;
use std::sync::Arc;

use crate::commands::server::botinfo::BotStats;
use crate::commands::server::commands::CommandSettings;
use crate::notifications::NotificationManager;
use crate::security::SecurityManager;

use std::time::SystemTime;

struct Handler;

#[async_trait]
impl EventHandler for Handler {
    async fn ready(&self, ctx: Context, ready: Ready) {
        println!("=================================");
        println!("Discord bot is connected!");
        println!("Logged in as: {}", ready.user.name);
        println!("Bot is ready.");
        if let Ok(manager) = community::manager(&ctx).await {
            if !manager
                .timer_started
                .swap(true, std::sync::atomic::Ordering::SeqCst)
            {
                tokio::spawn(community::scheduled::run(ctx.clone()));
            }
        }
        println!("=================================");
    }

    async fn guild_member_addition(&self, ctx: Context, member: Member) {
        if let Err(e) = security::automod::member_joined(&ctx, &member).await {
            eprintln!("Anti-raid: {:#}", e);
        }
        events::greeting::member_joined(&ctx, &member).await;
    }

    async fn interaction_create(&self, ctx: Context, interaction: serenity::all::Interaction) {
        if let serenity::all::Interaction::Component(component) = interaction {
            if let Err(e) = community::interactions::handle(&ctx, &component).await {
                eprintln!("Interaction error: {:#}", e);
            }
        }
    }

    async fn message_update(
        &self,
        ctx: Context,
        _old: Option<Message>,
        new: Option<Message>,
        event: serenity::all::MessageUpdateEvent,
    ) {
        // Embed-only updates do not require another image download.
        if event.content.is_none() && event.attachments.is_none() {
            return;
        }
        let message = match new {
            Some(message) => Some(message),
            None => event.channel_id.message(&ctx.http, event.id).await.ok(),
        };
        if let Some(mut message) = message {
            // REST message responses may omit the server ID carried by the event.
            if message.guild_id.is_none() {
                message.guild_id = event.guild_id;
            }
            if let Err(e) = security::handler::handle_edit(&ctx, &message).await {
                eprintln!("Edited message scan: {:#}", e);
            }
        }
    }

    async fn reaction_add(&self, ctx: Context, reaction: serenity::all::Reaction) {
        if let Err(e) = community::reaction_roles::event(&ctx, &reaction, true).await {
            eprintln!("Reaction role add: {:#}", e);
        }
    }

    async fn reaction_remove(&self, ctx: Context, reaction: serenity::all::Reaction) {
        if let Err(e) = community::reaction_roles::event(&ctx, &reaction, false).await {
            eprintln!("Reaction role remove: {:#}", e);
        }
    }

    async fn message(&self, ctx: Context, msg: Message) {
        if msg.author.bot {
            return;
        }

        match security::handler::handle_message(&ctx, &msg).await {
            Ok(true) => return,
            Ok(false) => {}
            Err(e) => eprintln!("Security handler error: {:?}", e),
        }

        if let Err(e) = leveling::handle_message(&ctx, &msg).await {
            eprintln!("Leveling: {:#}", e);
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
            "Command received: {}{} {:?} | Server: {:?} | User: {}",
            prefix, command_name, args, msg.guild_id, msg.author.name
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

        match command_name.as_str() {
            // AI
            "ai" => {
                ai::execute_command(&ctx, &msg, &args).await;
            }

            "ticket" | "reactionrole" | "giveaway" | "poll" => {
                community::commands::execute(&ctx, &msg, &command_name, &args).await;
            }
            "timeout" | "untimeout" | "lock" | "unlock" => {
                commands::moderation::extended::execute(&ctx, &msg, &command_name, &args).await;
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

            "clear" => {
                commands::moderation::clear::run(&ctx, &msg, &args).await;
            }
            "slowmode" => {
                commands::moderation::slowmode::run(&ctx, &msg, &args).await;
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
            "botinfo" | "bot-info" => {
                commands::server::botinfo::execute(&ctx, &msg, &args).await;
            }
            "settings" => {
                commands::server::settings::execute(&ctx, &msg, &args).await;
            }
            "verify" => {
                commands::server::verify::execute(&ctx, &msg, &args).await;
            }

            // Security
            "security" => {
                if let Some(guild_id) = msg.guild_id {
                    let settings = CommandSettings::load(guild_id.get());
                    if settings.is_enabled("security") {
                        if let Err(e) = security::commands::execute(&ctx, &msg, &args).await {
                            eprintln!("Security command error: {:?}", e);
                            let _ = community::say(
                                &ctx,
                                msg.channel_id,
                                format!("Security command failed: {}", e),
                            )
                            .await;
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
                } else {
                    if let Err(e) = security::commands::execute(&ctx, &msg, &args).await {
                        eprintln!("Security command error: {:?}", e);
                        let _ = community::say(
                            &ctx,
                            msg.channel_id,
                            format!("Security command failed: {}", e),
                        )
                        .await;
                    }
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

            // Economy: one server-specific transaction service for every command.
            "balance" | "bal" | "pay" | "give" | "daily" | "weekly" | "monthly" | "work"
            | "deposit" | "withdraw" | "leaderboard" | "richest" | "gamble" | "coinflip"
            | "slots" | "steal" | "rob" | "crime" | "shop" | "buy" | "sell" | "inventory"
            | "profile" | "fish" | "mine" | "hunt" | "jobs" | "job" | "quests" | "cooldowns" => {
                let canonical = match command_name.as_str() {
                    "bal" => "balance",
                    "richest" => "leaderboard",
                    other => other,
                };
                match canonical {
                    "balance" => commands::economy::balance::execute(&ctx, &msg, &args).await,
                    "pay" => commands::economy::pay::execute(&ctx, &msg, &args).await,
                    "daily" => commands::economy::daily::execute(&ctx, &msg, &args).await,
                    "work" => commands::economy::work::execute(&ctx, &msg, &args).await,
                    "deposit" => commands::economy::deposit::execute(&ctx, &msg, &args).await,
                    "withdraw" => commands::economy::withdraw::execute(&ctx, &msg, &args).await,
                    "leaderboard" => {
                        commands::economy::leaderboard::execute(&ctx, &msg, &args).await
                    }
                    "gamble" => commands::economy::gamble::execute(&ctx, &msg, &args).await,
                    "give" => commands::economy::give::execute(&ctx, &msg, &args).await,
                    "steal" => commands::economy::steal::execute(&ctx, &msg, &args).await,
                    _ => commands::economy::commands::execute(&ctx, &msg, canonical, &args).await,
                }
            }

            "levelroles" => {
                leveling::commands::execute_levelroles(&ctx, &msg, &args).await;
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

            _ => {}
        }
    }
}

fn main() -> Result<()> {
    println!("Starting bot...");

    dotenv::dotenv().ok();

    // Offline diagnostics must work without a bot token or a Discord connection.
    let mut arguments = env::args_os().skip(1);
    if arguments.next().as_deref() == Some(std::ffi::OsStr::new("--check-images")) {
        let manager = SecurityManager::new();
        let directory = arguments
            .next()
            .map(std::path::PathBuf::from)
            .unwrap_or_else(|| manager.images_directory());
        println!("Checking scam images in {}", directory.display());
        let mut detector = security::image_detector::ImageDetector::new();
        let report = security::image_loader::load_reference_images(&mut detector, &directory)?;
        println!(
            "Loaded: {}; failed: {}; skipped non-images: {}; folder: {}",
            report.loaded,
            report.failed,
            report.skipped,
            report.directory.display()
        );
        anyhow::ensure!(report.loaded > 0, "No readable reference pictures found. Check the folder above or pass the full image-folder path to --check-images.");
        return Ok(());
    }

    let token = env::var("DISCORD_TOKEN").expect("DISCORD_TOKEN environment variable is not set.");

    let intents = GatewayIntents::GUILDS
        | GatewayIntents::GUILD_MESSAGES
        | GatewayIntents::GUILD_MESSAGE_REACTIONS
        | GatewayIntents::MESSAGE_CONTENT
        | GatewayIntents::GUILD_MEMBERS
        | GatewayIntents::GUILD_VOICE_STATES;

    // Load security images in blocking context before async runtime
    let security_manager = Arc::new(SecurityManager::new());
    if let Err(e) = security_manager.load_reference_images() {
        eprintln!("Scam image loading failed: {}", e);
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

            let notification_manager = NotificationManager::new();
            let notification_manager_clone = notification_manager.clone();
            let notification_manager_clone2 = notification_manager.clone();

            let http = client.http.clone();
            tokio::spawn(async move {
                notification_manager.start(http).await;
            });

            tokio::spawn(async move {
                let mut interval = tokio::time::interval(std::time::Duration::from_secs(300));
                loop {
                    interval.tick().await;
                    let guilds: Vec<u64> = notification_manager_clone
                        .settings
                        .read()
                        .await
                        .keys()
                        .copied()
                        .collect();
                    for guild_id in guilds {
                        notification_manager_clone.load_settings(guild_id).await;
                    }
                }
            });

            tokio::spawn(async move {
                let mut interval = tokio::time::interval(std::time::Duration::from_secs(3600));
                loop {
                    interval.tick().await;
                    notification_manager_clone2
                        .duplicate_tracker
                        .cleanup_old_entries()
                        .await;
                }
            });

            // Insert security manager and bot stats into client data
            {
                let mut data = client.data.write().await;
                data.insert::<SecurityManager>(security_manager.clone());
                data.insert::<BotStats>(bot_stats);
                data.insert::<community::CommunityManager>(Arc::new(
                    community::CommunityManager::default(),
                ));
            }

            println!("Connecting to Discord...");

            if let Err(error) = client.start().await {
                eprintln!("Discord client error: {:?}", error);
            }

            Ok::<(), anyhow::Error>(())
        })
}
