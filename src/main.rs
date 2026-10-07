mod commands;
mod dashboard;
mod events;
mod storage;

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

use crate::commands::server::commands::CommandSettings;

struct Handler;

#[async_trait]
impl EventHandler for Handler {
    async fn ready(
        &self,
        _ctx: Context,
        ready: Ready,
    ) {
        println!("=================================");
        println!("Discord bot is connected!");
        println!(
            "Logged in as: {}",
            ready.user.name
        );
        println!("Bot is ready.");
        println!("=================================");
    }

    async fn guild_member_addition(
        &self,
        ctx: Context,
        member: Member,
    ) {
        events::greeting::member_joined(
            &ctx,
            &member,
        )
        .await;
    }

    async fn message(
        &self,
        ctx: Context,
        msg: Message,
    ) {
        if msg.author.bot {
            return;
        }

        let prefixes = [
            "!",
            ",",
            ".",
            "?",
        ];

        let prefix = match prefixes
            .iter()
            .find(|prefix| {
                msg.content
                    .starts_with(*prefix)
            })
        {
            Some(prefix) => *prefix,

            None => return,
        };

        let command_content =
            msg.content[prefix.len()..]
                .trim();

        if command_content.is_empty() {
            return;
        }

        let mut parts =
            command_content
                .split_whitespace();

        let command_name =
            match parts.next() {
                Some(command) =>
                    command.to_lowercase(),

                None => return,
            };

        let args: Vec<&str> =
            parts.collect();

        println!(
            "Command received: {}{} {:?} | Server: {:?} | User: {}",
            prefix,
            command_name,
            args,
            msg.guild_id,
            msg.author.name
        );

        // -------------------------
        // SERVER COMMAND SETTINGS
        // -------------------------

        if let Some(guild_id) =
            msg.guild_id
        {
            let settings =
                CommandSettings::load(
                    guild_id.get(),
                );

            if !settings.is_enabled(
                &command_name,
            ) {
                let _ = msg
                    .channel_id
                    .say(
                        &ctx.http,
                        format!(
                            "❌ The `{}{}`
command has been disabled on this server.",
                            prefix,
                            command_name
                        ),
                    )
                    .await;

                return;
            }
        }

        // -------------------------
        // COMMANDS
        // -------------------------

        match command_name.as_str() {
            "ban" => {
                commands::moderation::ban::execute(
                    &ctx,
                    &msg,
                    &args,
                )
                .await;
            }

            "kick" => {
                commands::moderation::kick::execute(
                    &ctx,
                    &msg,
                    &args,
                )
                .await;
            }

            "unban" => {
                commands::moderation::unban::execute(
                    &ctx,
                    &msg,
                    &args,
                )
                .await;
            }

            "warn" => {
                commands::moderation::warn::execute(
                    &ctx,
                    &msg,
                    &args,
                )
                .await;
            }

            "warnings" => {
                commands::moderation::warnings::execute(
                    &ctx,
                    &msg,
                    &args,
                )
                .await;
            }

            "help" => {
                commands::server::help::execute(
                    &ctx,
                    &msg,
                    &args,
                )
                .await;
            }

            "ping" => {
                commands::server::ping::execute(
                    &ctx,
                    &msg,
                    &args,
                )
                .await;
            }

            "serverinfo"
            | "server-info" => {
                commands::server::serverinfo::execute(
                    &ctx,
                    &msg,
                    &args,
                )
                .await;
            }

            "userinfo"
            | "user-info" => {
                commands::server::userinfo::execute(
                    &ctx,
                    &msg,
                    &args,
                )
                .await;
            }

            "botinfo"
            | "bot-info" => {
                commands::server::botinfo::execute(
                    &ctx,
                    &msg,
                    &args,
                )
                .await;
            }

            "settings" => {
                commands::server::settings::execute(
                    &ctx,
                    &msg,
                    &args,
                )
                .await;
            }

            "verify" => {
                commands::server::verify::execute(
                    &ctx,
                    &msg,
                    &args,
                )
                .await;
            }

            "join" => {
                commands::music::join::execute(
                    &ctx,
                    &msg,
                    &args,
                )
                .await;
            }

            "leave" => {
                commands::music::leave::execute(
                    &ctx,
                    &msg,
                    &args,
                )
                .await;
            }

            "play" => {
                commands::music::play::execute(
                    &ctx,
                    &msg,
                    &args,
                )
                .await;
            }

            "skip" => {
                commands::music::skip::execute(
                    &ctx,
                    &msg,
                    &args,
                )
                .await;
            }

            "pause" => {
                commands::music::pause::execute(
                    &ctx,
                    &msg,
                    &args,
                )
                .await;
            }

            "resume" => {
                commands::music::resume::execute(
                    &ctx,
                    &msg,
                    &args,
                )
                .await;
            }

            "stop" => {
                commands::music::stop::execute(
                    &ctx,
                    &msg,
                    &args,
                )
                .await;
            }

            "queue" => {
                commands::music::queue::execute(
                    &ctx,
                    &msg,
                    &args,
                )
                .await;
            }

            "nowplaying"
            | "now-playing"
            | "np" => {
                commands::music::nowplaying::execute(
                    &ctx,
                    &msg,
                    &args,
                )
                .await;
            }

            "volume"
            | "vol" => {
                commands::music::volume::execute(
                    &ctx,
                    &msg,
                    &args,
                )
                .await;
            }

            "playlist" => {
                commands::music::playlist::execute(
                    &ctx,
                    &msg,
                    &args,
                )
                .await;
            }

            _ => {}
        }
    }
}

#[tokio::main]
async fn main() -> Result<()> {
    println!(
        "Starting Discord bot..."
    );

    dotenv::dotenv().ok();

    let token =
        env::var("DISCORD_TOKEN")
            .expect(
                "DISCORD_TOKEN environment variable is not set."
            );

    let intents =
        GatewayIntents::GUILDS
        | GatewayIntents::GUILD_MESSAGES
        | GatewayIntents::MESSAGE_CONTENT
        | GatewayIntents::GUILD_MEMBERS
        | GatewayIntents::GUILD_VOICE_STATES;

    tokio::spawn(async {
        if let Err(error) =
            dashboard::start().await
        {
            eprintln!(
                "Dashboard error: {:?}",
                error
            );
        }
    });

    let mut client =
        Client::builder(
            &token,
            intents,
        )
        .event_handler(Handler)
        .register_songbird()
        .await?;

    println!(
        "Connecting to Discord..."
    );

    if let Err(error) =
        client.start().await
    {
        eprintln!(
            "Discord client error: {:?}",
            error
        );
    }

    Ok(())
}