use anyhow::Result;
use serenity::{
    model::channel::Message,
    prelude::Context,
};

use crate::{commands::community::Invocation, storage};

static SETTINGS_LOCK: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

/// `!automod <subcommand>` — friendly front-end for the automod filters
/// stored in security.json.
pub async fn execute(ctx: &Context, msg: &Message, args: &[&str]) -> Result<()> {
    let guild_id = msg
        .guild_id
        .ok_or_else(|| anyhow::anyhow!("This command can only be used in a server"))?;

    let command = Invocation::new(ctx, msg, args);
    command
        .require_guild(serenity::all::Permissions::MANAGE_GUILD)
        .await?;

    let _lock = SETTINGS_LOCK.lock().await;
    let mut settings = super::load_settings(guild_id.get())?;

    let subcommand = args.first().map(|arg| arg.to_lowercase());
    let toggle = args.get(1).map(|arg| arg.to_lowercase());

    let on_off = |value: Option<&String>| -> Option<bool> {
        match value.map(String::as_str) {
            Some("on" | "true" | "enable" | "enabled") => Some(true),
            Some("off" | "false" | "disable" | "disabled") => Some(false),
            _ => None,
        }
    };

    let reply = |text: String| {
        let http = ctx.http.clone();
        let channel = msg.channel_id;
        async move {
            let _ = channel.say(&http, text).await;
        }
    };

    match subcommand.as_deref() {
        Some("on") => {
            settings.automod_enabled = true;
            storage::save_json(guild_id.get(), "security.json", &settings)?;
            reply("🤖 Automod is now **enabled**. Use `!automod status` to see the filters.".into()).await;
        }
        Some("off") => {
            settings.automod_enabled = false;
            storage::save_json(guild_id.get(), "security.json", &settings)?;
            reply("🤖 Automod is now **disabled**.".into()).await;
        }
        Some("status") | None => {
            let state = |enabled: bool| if enabled { "on" } else { "off" };
            let text = format!(
                "**Automod status**\n\
                 Master switch: {}\n\
                 • Spam filter: {} (needs `!security antispam on`)\n\
                 • Caps filter: {}\n\
                 • Invite filter: {}\n\
                 • Mention filter: {}\n\
                 • Repeat filter: {}\n\
                 • Blocked links: {}\n\
                 • Blocked words: {}\n\n\
                 Commands: `!automod on/off` · `!automod spam|caps|invites|mentions|repeats|links|words on/off`",
                state(settings.automod_enabled),
                state(settings.anti_spam_enabled),
                state(settings.caps_enabled),
                state(settings.invite_enabled),
                state(settings.mention_enabled),
                state(settings.repeat_enabled),
                state(settings.blocked_links_enabled),
                state(settings.blocked_words_enabled),
            );
            reply(text).await;
        }
        Some(name @ ("spam" | "caps" | "invites" | "mentions" | "repeats" | "links" | "words")) => {
            let Some(enabled) = on_off(toggle.as_ref()) else {
                reply(format!("Usage: `!automod {name} on/off`")).await;
                return Ok(());
            };

            match name {
                "spam" => settings.anti_spam_enabled = enabled,
                "caps" => settings.caps_enabled = enabled,
                "invites" => settings.invite_enabled = enabled,
                "mentions" => settings.mention_enabled = enabled,
                "repeats" => settings.repeat_enabled = enabled,
                "links" => settings.blocked_links_enabled = enabled,
                "words" => settings.blocked_words_enabled = enabled,
                _ => unreachable!(),
            }

            storage::save_json(guild_id.get(), "security.json", &settings)?;
            reply(format!(
                "Automod **{name}** filter is now **{}**.",
                if enabled { "on" } else { "off" }
            ))
            .await;
        }
        _ => {
            reply(
                "Automod commands:\n\
                 `!automod on/off` — master switch\n\
                 `!automod spam on/off` — rapid-message filter\n\
                 `!automod caps on/off` — ALL CAPS filter\n\
                 `!automod invites on/off` — Discord invite links\n\
                 `!automod mentions on/off` — mass mentions\n\
                 `!automod repeats on/off` — repeated messages\n\
                 `!automod links on/off` — blocked links (see `!security blocklink`)\n\
                 `!automod words on/off` — blocked words (see `!security blockword`)\n\
                 `!automod status` — show current filters"
                    .into(),
            )
            .await;
        }
    }

    Ok(())
}
