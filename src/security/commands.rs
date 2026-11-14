use crate::security::SecurityManager;
use anyhow::Result;
use serenity::{model::channel::Message, prelude::Context};

pub async fn execute(ctx: &Context, msg: &Message, args: &[&str]) -> Result<()> {
    let manager = {
        let data = ctx.data.read().await;
        data.get::<SecurityManager>().cloned()
    };

    let manager = match manager {
        Some(m) => m,
        None => {
            msg.channel_id
                .say(&ctx.http, "Security manager not initialized.")
                .await?;
            return Ok(());
        }
    };
    if args.is_empty() {
        crate::commands::server::help::execute(ctx, msg, &["security"]).await;
        return Ok(());
    }

    let subcommand = args[0].to_lowercase();
    let guild_id = msg
        .guild_id
        .ok_or_else(|| anyhow::anyhow!("This command can only be used in a server"))?;

    if !crate::community::permissions(ctx, guild_id, msg.author.id, msg.channel_id)
        .await?
        .manage_guild()
    {
        msg.channel_id
            .say(
                &ctx.http,
                "You need the Manage Server permission to change security settings.",
            )
            .await?;
        return Ok(());
    }
    let mut settings = manager.load_settings(guild_id.get())?;

    match subcommand.as_str() {
        "status" => {
            let references = manager.image_detector.lock().await.reference_hashes.len();
            msg.channel_id.say(&ctx.http, format!(
                "Security status: anti-spam {}, anti-raid {}, scam images {} ({} unique references loaded). Blocked words: {}; blocked links: {}. Anti-nuke enforcement is unavailable.",
                settings.anti_spam_enabled, settings.anti_raid_enabled, settings.scam_image_detection_enabled, references,
                settings.blocked_words.len(), settings.blocked_links.len())).await?;
        }
        "unexemptrole" | "unexemptuser" => {
            anyhow::ensure!(
                args.len() == 2,
                "Usage: !security unexemptrole @role or !security unexemptuser @user"
            );
            let id = crate::community::models::snowflake(args[1])?;
            if subcommand == "unexemptrole" {
                settings.exempt_roles.remove(&id);
            } else {
                settings.exempt_users.remove(&id);
            }
            manager.save_settings(guild_id.get(), &settings)?;
            msg.channel_id
                .say(&ctx.http, "Security exemption removed.")
                .await?;
        }
        "setup" => {
            if args.len() < 2 {
                msg.channel_id
                    .say(&ctx.http, "Usage: `!security setup #channel`")
                    .await?;
                return Ok(());
            }

            let channel_id = crate::community::models::snowflake(args[1])?;

            settings.log_channel_id = Some(channel_id);

            manager.save_settings(guild_id.get(), &settings)?;

            msg.channel_id
                .say(
                    &ctx.http,
                    format!("Security log channel set to <#{}>", channel_id),
                )
                .await?;
        }

        "antiraid" => {
            if args.len() < 2 {
                msg.channel_id
                    .say(&ctx.http, "Usage: `!security antiraid on/off`")
                    .await?;
                return Ok(());
            }

            let enabled = match args[1].to_lowercase().as_str() {
                "on" | "true" | "enable" => true,
                "off" | "false" | "disable" => false,
                _ => {
                    msg.channel_id
                        .say(&ctx.http, "Usage: `!security antiraid on/off`")
                        .await?;
                    return Ok(());
                }
            };

            settings.anti_raid_enabled = enabled;

            manager.save_settings(guild_id.get(), &settings)?;

            msg.channel_id
                .say(
                    &ctx.http,
                    format!("Anti-raid {}", if enabled { "enabled" } else { "disabled" }),
                )
                .await?;
        }

        "antispam" => {
            if args.len() < 2 {
                msg.channel_id
                    .say(&ctx.http, "Usage: `!security antispam on/off`")
                    .await?;
                return Ok(());
            }

            let enabled = match args[1].to_lowercase().as_str() {
                "on" | "true" | "enable" => true,
                "off" | "false" | "disable" => false,
                _ => {
                    msg.channel_id
                        .say(&ctx.http, "Usage: `!security antispam on/off`")
                        .await?;
                    return Ok(());
                }
            };

            settings.anti_spam_enabled = enabled;

            manager.save_settings(guild_id.get(), &settings)?;

            msg.channel_id
                .say(
                    &ctx.http,
                    format!("Anti-spam {}", if enabled { "enabled" } else { "disabled" }),
                )
                .await?;
        }

        "antinuke" => {
            settings.anti_nuke_enabled = false;
            manager.save_settings(guild_id.get(), &settings)?;
            msg.channel_id.say(&ctx.http, "Anti-nuke enforcement is not implemented. Use anti-spam, anti-raid, link/word filters and scam-image detection instead.").await?;
        }

        "blocklink" => {
            if args.len() < 2 {
                msg.channel_id
                    .say(&ctx.http, "Usage: `!security blocklink <url>`")
                    .await?;
                return Ok(());
            }

            let link = args[1].to_lowercase();

            settings.blocked_links.insert(link);

            manager.save_settings(guild_id.get(), &settings)?;

            msg.channel_id
                .say(&ctx.http, format!("Blocked link: {}", args[1]))
                .await?;
        }

        "unblocklink" => {
            if args.len() < 2 {
                msg.channel_id
                    .say(&ctx.http, "Usage: `!security unblocklink <url>`")
                    .await?;
                return Ok(());
            }

            let link = args[1].to_lowercase();

            settings.blocked_links.remove(&link);

            manager.save_settings(guild_id.get(), &settings)?;

            msg.channel_id
                .say(&ctx.http, format!("Unblocked link: {}", args[1]))
                .await?;
        }

        "blockword" => {
            if args.len() < 2 {
                msg.channel_id
                    .say(&ctx.http, "Usage: `!security blockword <word>`")
                    .await?;
                return Ok(());
            }

            let word = args[1].to_lowercase();

            settings.blocked_words.insert(word);

            manager.save_settings(guild_id.get(), &settings)?;

            msg.channel_id
                .say(&ctx.http, format!("Blocked word: {}", args[1]))
                .await?;
        }

        "unblockword" => {
            if args.len() < 2 {
                msg.channel_id
                    .say(&ctx.http, "Usage: `!security unblockword <word>`")
                    .await?;
                return Ok(());
            }

            let word = args[1].to_lowercase();

            settings.blocked_words.remove(&word);

            manager.save_settings(guild_id.get(), &settings)?;

            msg.channel_id
                .say(&ctx.http, format!("Unblocked word: {}", args[1]))
                .await?;
        }

        "exemptrole" => {
            if args.len() < 2 {
                msg.channel_id
                    .say(&ctx.http, "Usage: `!security exemptrole @role`")
                    .await?;
                return Ok(());
            }

            let role_id = crate::community::models::snowflake(args[1])?;

            settings.exempt_roles.insert(role_id);

            manager.save_settings(guild_id.get(), &settings)?;

            msg.channel_id
                .say(&ctx.http, format!("Exempted role from security checks"))
                .await?;
        }

        "exemptuser" => {
            if args.len() < 2 {
                msg.channel_id
                    .say(&ctx.http, "Usage: `!security exemptuser @user`")
                    .await?;
                return Ok(());
            }

            let user_id = crate::community::models::snowflake(args[1])?;

            settings.exempt_users.insert(user_id);

            manager.save_settings(guild_id.get(), &settings)?;

            msg.channel_id
                .say(&ctx.http, format!("Exempted user from security checks"))
                .await?;
        }

        "scamdetection" => {
            if args.len() < 2 {
                msg.channel_id
                    .say(&ctx.http, "Usage: `!security scamdetection on/off`")
                    .await?;
                return Ok(());
            }

            let enabled = match args[1].to_lowercase().as_str() {
                "on" | "true" | "enable" => true,
                "off" | "false" | "disable" => false,
                _ => {
                    msg.channel_id
                        .say(&ctx.http, "Usage: `!security scamdetection on/off`")
                        .await?;
                    return Ok(());
                }
            };

            settings.scam_image_detection_enabled = enabled;

            manager.save_settings(guild_id.get(), &settings)?;

            msg.channel_id
                .say(
                    &ctx.http,
                    format!(
                        "Scam image detection {}",
                        if enabled { "enabled" } else { "disabled" }
                    ),
                )
                .await?;
        }

        "reloadimages" => {
            let manager_clone = manager.clone();
            let result =
                tokio::task::spawn_blocking(move || manager_clone.load_reference_images()).await?;
            let message = match result {
                Ok(report) => format!("Loaded {} scam reference images ({} failed, {} non-images skipped) from `{}`.{}{}",
                    report.loaded, report.failed, report.skipped, report.directory.display(),
                    if report.loaded == 0 { " No readable pictures found in this folder." } else { "" },
                    if report.errors.is_empty() { String::new() } else {
                        format!("\nFile errors: {}", report.errors.join("; ").chars().take(900).collect::<String>())
                    }),
                Err(e) => format!("Could not reload scam images: {}. Previous references kept. Check SCAM_IMAGES_DIR and folder permissions.", e),
            };
            msg.channel_id.say(&ctx.http, message).await?;
        }

        _ => {
            msg.channel_id
                .say(&ctx.http, "Unknown subcommand. Use `!security` for help.")
                .await?;
        }
    }

    Ok(())
}
