use super::*;
use anyhow::{ensure, Result};

pub async fn handle(ctx: &Context, component: &ComponentInteraction) -> Result<()> {
    if !component.data.custom_id.starts_with("nova:") {
        return Ok(());
    }
    // Acknowledge before taking the state lock or making Discord API requests.
    component.defer_ephemeral(&ctx.http).await?;
    let result = process(ctx, component).await;
    let text = match result {
        Ok(text) => text,
        Err(e) => {
            eprintln!("Community button: {:#}", e);
            format!("Could not complete that action: {}", e)
        }
    };
    component
        .edit_response(
            &ctx.http,
            EditInteractionResponse::new()
                .content(text)
                .allowed_mentions(no_mentions()),
        )
        .await?;
    Ok(())
}

async fn process(ctx: &Context, component: &ComponentInteraction) -> Result<String> {
    let guild = component
        .guild_id
        .ok_or_else(|| anyhow::anyhow!("Use these buttons in a server."))?;
    ensure!(!component.user.bot, "Bots cannot use community buttons.");
    ensure!(
        component.message.author.id == ctx.cache.current_user().id,
        "This is not a NovaBot control message."
    );
    let feature = component.data.custom_id.split(':').nth(1).unwrap_or("");
    let settings = crate::commands::server::commands::CommandSettings::load(guild.get());
    ensure!(
        settings.is_enabled(feature),
        "This feature is disabled on this server."
    );
    let manager = manager(ctx).await?;
    let _guard = manager.gate.lock().await;
    let mut state = load(guild)?;
    let id = component.message.id.get();
    let now = chrono::Utc::now().timestamp();
    match component.data.custom_id.as_str() {
        "nova:ticket:open" => {
            ensure!(
                state
                    .ticket_config
                    .as_ref()
                    .is_some_and(|c| c.panels.contains(&id)),
                "This ticket panel is no longer active."
            );
            tickets::open(ctx, guild, component.user.id, &mut state).await
        }
        "nova:ticket:close" => {
            ensure!(
                state
                    .tickets
                    .get(&component.channel_id.get())
                    .is_some_and(|t| t.control_message_id == id),
                "This is not the active ticket control."
            );
            tickets::close(
                ctx,
                guild,
                component.channel_id,
                component.user.id,
                &mut state,
                false,
            )
            .await
        }
        "nova:giveaway:join" => {
            let giveaway = state
                .giveaways
                .get_mut(&id)
                .ok_or_else(|| anyhow::anyhow!("This giveaway is not registered."))?;
            ensure!(
                giveaway.channel_id == component.channel_id.get(),
                "Wrong giveaway channel."
            );
            ensure!(
                !giveaway.ended && now < giveaway.ends_at,
                "This giveaway has ended."
            );
            // Discord sends this interaction only for a current server member.
            ensure!(
                component.member.is_some(),
                "Only current server members can enter."
            );
            let joined = if giveaway.entrants.remove(&component.user.id.get()) {
                false
            } else {
                giveaway.entrants.insert(component.user.id.get());
                true
            };
            let snapshot = giveaway.clone();
            save(guild, &state)?;
            if let Err(e) = component
                .channel_id
                .edit_message(
                    &ctx.http,
                    id,
                    EditMessage::new()
                        .embed(scheduled::giveaway_embed(&snapshot))
                        .allowed_mentions(no_mentions()),
                )
                .await
            {
                eprintln!("Giveaway entry display: {}", e);
            }
            Ok(if joined {
                "You're entered! Click again to leave."
            } else {
                "You have left the giveaway."
            }
            .into())
        }
        action if action.starts_with("nova:poll:") => {
            let option = action.trim_start_matches("nova:poll:").parse::<usize>()?;
            let poll = state
                .polls
                .get_mut(&id)
                .ok_or_else(|| anyhow::anyhow!("This poll is not registered."))?;
            ensure!(
                poll.channel_id == component.channel_id.get(),
                "Wrong poll channel."
            );
            poll.vote(component.user.id.get(), option, now)?;
            let snapshot = poll.clone();
            save(guild, &state)?;
            if let Err(e) = component
                .channel_id
                .edit_message(
                    &ctx.http,
                    id,
                    EditMessage::new()
                        .embed(scheduled::poll_embed(&snapshot))
                        .allowed_mentions(no_mentions()),
                )
                .await
            {
                eprintln!("Poll vote display: {}", e);
            }
            Ok(format!(
                "Your vote for option {} is saved. You can change it before the poll closes.",
                option + 1
            ))
        }
        _ => anyhow::bail!("Unknown button action."),
    }
}
