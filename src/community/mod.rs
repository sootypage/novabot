pub mod commands;
pub mod interactions;
pub mod models;
pub mod reaction_roles;
pub mod scheduled;
pub mod tickets;

use anyhow::{Context as _, Result};
use models::GuildState;
use serenity::{all::*, prelude::TypeMapKey};
use std::sync::Arc;

#[derive(Default)]
pub struct CommunityManager {
    // Serialize state changes, including overlapping button clicks and timers.
    pub gate: tokio::sync::Mutex<()>,
    pub timer_started: std::sync::atomic::AtomicBool,
}

impl TypeMapKey for CommunityManager {
    type Value = Arc<Self>;
}

pub async fn manager(ctx: &Context) -> Result<Arc<CommunityManager>> {
    ctx.data
        .read()
        .await
        .get::<CommunityManager>()
        .cloned()
        .ok_or_else(|| anyhow::anyhow!("Community features are not initialized."))
}

pub fn load(guild: GuildId) -> Result<GuildState> {
    Ok(crate::storage::load_json(guild.get(), "community.json")?.unwrap_or_default())
}

pub fn save(guild: GuildId, state: &GuildState) -> Result<()> {
    write_state(
        &crate::storage::server_file(guild.get(), "community.json")?,
        state,
    )
}

fn write_state(path: &std::path::Path, state: &GuildState) -> Result<()> {
    let temporary = path.with_extension(format!("{}.tmp", uuid::Uuid::new_v4()));
    let result = (|| -> Result<()> {
        use std::io::Write;
        let mut file = std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&temporary)
            .context("Creating temporary community state")?;
        file.write_all(&serde_json::to_vec_pretty(state)?)?;
        file.sync_all().context("Flushing community state")?;
        drop(file);
        std::fs::rename(&temporary, path).context("Replacing community state")?;
        Ok(())
    })();
    if result.is_err() {
        let _ = std::fs::remove_file(&temporary);
    }
    result
}

pub fn no_mentions() -> CreateAllowedMentions {
    CreateAllowedMentions::new()
}

pub async fn say(ctx: &Context, channel: ChannelId, text: impl Into<String>) -> Result<Message> {
    Ok(channel
        .send_message(
            &ctx.http,
            CreateMessage::new()
                .content(text)
                .allowed_mentions(no_mentions()),
        )
        .await?)
}

pub async fn permissions(
    ctx: &Context,
    guild: GuildId,
    user: UserId,
    channel: ChannelId,
) -> Result<Permissions> {
    let member = guild.member(&ctx.http, user).await?;
    let partial = guild.to_partial_guild(&ctx.http).await?;
    let channel = channel
        .to_channel(&ctx.http)
        .await?
        .guild()
        .ok_or_else(|| anyhow::anyhow!("Use this in a server text channel."))?;
    anyhow::ensure!(
        channel.guild_id == guild,
        "Channel belongs to a different server."
    );
    Ok(partial.user_permissions_in(&channel, &member))
}

pub async fn require(ctx: &Context, msg: &Message, permission: Permissions) -> Result<GuildId> {
    let guild = msg
        .guild_id
        .ok_or_else(|| anyhow::anyhow!("Use this command in a server."))?;
    anyhow::ensure!(
        permissions(ctx, guild, msg.author.id, msg.channel_id)
            .await?
            .contains(permission),
        "You need the {} permission to use this command.",
        permission
    );
    Ok(guild)
}

pub fn component_button(
    id: &str,
    label: &str,
    style: ButtonStyle,
    disabled: bool,
) -> CreateActionRow {
    CreateActionRow::Buttons(vec![CreateButton::new(id)
        .label(label)
        .style(style)
        .disabled(disabled)])
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn state_survives_atomic_replacement() {
        let folder = std::env::temp_dir().join(format!("nova-state-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir(&folder).unwrap();
        let path = folder.join("community.json");
        let mut state = GuildState::default();
        write_state(&path, &state).unwrap();
        state.tickets.insert(
            1,
            models::Ticket {
                owner_id: 2,
                support_role_id: 3,
                control_message_id: 4,
                closed: false,
            },
        );
        write_state(&path, &state).unwrap();
        let restored: GuildState = serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap();
        assert_eq!(restored.tickets[&1].owner_id, 2);
        std::fs::remove_dir_all(folder).unwrap();
    }
}
