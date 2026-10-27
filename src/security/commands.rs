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
        msg.channel_id
            .say(
                &ctx.http,
                "Usage: `!security <subcommand>`\n\n\
                 Subcommands:\n\
                 • `setup #channel` - Set the security log channel\n\
                 • `antiraid on/off` - Enable/disable anti-raid\n\
                 • `antispam on/off` - Enable/disable anti-spam\n\
                 • `antinuke on/off` - Enable/disable anti-nuke\n\
                 • `blocklink <url>` - Block a specific link\n\
                 • `unblocklink <url>` - Unblock a link\n\
                 • `blockword <word>` - Block a specific word\n\
                 • `unblockword <word>` - Unblock a word\n\
                 • `exemptrole @role` - Exempt a role from security\n\
                 • `exemptuser @user` - Exempt a user from security\n\
                 • `scamdetection on/off` - Enable/disable scam image detection\n\
                 • `reloadimages` - Reload reference images from scam_images directory",
            )
            .await?;
        return Ok(());
    }

    let subcommand = args[0].to_lowercase();
    let guild_id = msg
        .guild_id
        .ok_or_else(|| anyhow::anyhow!("This command can only be used in a server"))?;

    let member = guild_id.member(&ctx.http, msg.author.id).await?;
    if !member.permissions(&ctx.cache)?.manage_guild() {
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
        "setup" => {
            if args.len() < 2 {
                msg.channel_id
                    .say(&ctx.http, "Usage: `!security setup #channel`")
                    .await?;
                return Ok(());
            }

            let channel_id = crate::commands::helpers::parse_channel_id(args[1]);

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
            if args.len() < 2 {
                msg.channel_id
                    .say(&ctx.http, "Usage: `!security antinuke on/off`")
                    .await?;
                return Ok(());
            }

            let enabled = match args[1].to_lowercase().as_str() {
                "on" | "true" | "enable" => true,
                "off" | "false" | "disable" => false,
                _ => {
                    msg.channel_id
                        .say(&ctx.http, "Usage: `!security antinuke on/off`")
                        .await?;
                    return Ok(());
                }
            };

            settings.anti_nuke_enabled = enabled;

            manager.save_settings(guild_id.get(), &settings)?;

            msg.channel_id
                .say(
                    &ctx.http,
                    format!("Anti-nuke {}", if enabled { "enabled" } else { "disabled" }),
                )
                .await?;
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

            let role_id = crate::commands::helpers::parse_role_id(args[1]);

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

            let user_id = crate::commands::helpers::parse_user_id(args[1]);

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
