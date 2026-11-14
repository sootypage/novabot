use super::{models::*, *};
use anyhow::{ensure, Result};

fn owner_overwrite(owner: u64, closed: bool) -> PermissionOverwrite {
    let send = Permissions::SEND_MESSAGES
        | Permissions::ADD_REACTIONS
        | Permissions::ATTACH_FILES
        | Permissions::SEND_MESSAGES_IN_THREADS
        | Permissions::CREATE_PUBLIC_THREADS
        | Permissions::CREATE_PRIVATE_THREADS;
    PermissionOverwrite {
        kind: PermissionOverwriteType::Member(UserId::new(owner)),
        allow: Permissions::VIEW_CHANNEL
            | Permissions::READ_MESSAGE_HISTORY
            | if closed { Permissions::empty() } else { send },
        deny: if closed { send } else { Permissions::empty() },
    }
}

pub async fn open(
    ctx: &Context,
    guild: GuildId,
    user: UserId,
    state: &mut GuildState,
) -> Result<String> {
    if let Some((&channel, _)) = state
        .tickets
        .iter()
        .find(|(_, t)| t.owner_id == user.get() && !t.closed)
    {
        match ChannelId::new(channel).to_channel(&ctx.http).await {
            Ok(_) => return Ok(format!("You already have an open ticket: <#{}>.", channel)),
            Err(serenity::Error::Http(error))
                if error.status_code().is_some_and(|code| code.as_u16() == 404) =>
            {
                state.tickets.get_mut(&channel).unwrap().closed = true;
                save(guild, state)?;
            }
            Err(error) => return Err(error.into()),
        }
    }
    let config = state.ticket_config.clone().ok_or_else(|| {
        anyhow::anyhow!("Tickets are not set up yet. Ask a server manager to run !ticket setup.")
    })?;
    let category = ChannelId::new(config.category_id)
        .to_channel(&ctx.http)
        .await?
        .guild()
        .ok_or_else(|| anyhow::anyhow!("The ticket category no longer exists."))?;
    ensure!(
        category.guild_id == guild && category.kind == ChannelType::Category,
        "The configured ticket category is invalid."
    );
    let roles = guild.roles(&ctx.http).await?;
    ensure!(
        roles.contains_key(&RoleId::new(config.support_role_id)),
        "The support role no longer exists. Ask a manager to run !ticket setup again."
    );
    let bot = ctx.cache.current_user().id;
    let channel = guild
        .create_channel(
            &ctx.http,
            CreateChannel::new(format!("ticket-{}", user))
                .kind(ChannelType::Text)
                .category(config.category_id)
                .topic(format!("NovaBot support ticket | Owner: {}", user))
                .permissions(vec![
                    PermissionOverwrite {
                        kind: PermissionOverwriteType::Role(RoleId::new(guild.get())),
                        allow: Permissions::empty(),
                        deny: Permissions::VIEW_CHANNEL,
                    },
                    owner_overwrite(user.get(), false),
                    PermissionOverwrite {
                        kind: PermissionOverwriteType::Role(RoleId::new(config.support_role_id)),
                        allow: Permissions::VIEW_CHANNEL
                            | Permissions::SEND_MESSAGES
                            | Permissions::READ_MESSAGE_HISTORY
                            | Permissions::ATTACH_FILES,
                        deny: Permissions::empty(),
                    },
                    PermissionOverwrite {
                        kind: PermissionOverwriteType::Member(bot),
                        allow: Permissions::VIEW_CHANNEL
                            | Permissions::SEND_MESSAGES
                            | Permissions::READ_MESSAGE_HISTORY
                            | Permissions::MANAGE_CHANNELS
                            | Permissions::ATTACH_FILES
                            | Permissions::EMBED_LINKS,
                        deny: Permissions::empty(),
                    },
                ]),
        )
        .await?;
    let result = async {
        let message = channel.id.send_message(&ctx.http, CreateMessage::new()
            .content(format!("Welcome <@{}>. Describe what you need help with. The support team can view this channel.\nClose the ticket with the button or `!ticket close`. Messages are kept when a ticket closes.", user))
            .allowed_mentions(no_mentions())
            .components(vec![component_button("nova:ticket:close", "Close ticket", ButtonStyle::Danger, false)])).await?;
        state.tickets.insert(channel.id.get(), Ticket { owner_id: user.get(), support_role_id: config.support_role_id, control_message_id: message.id.get(), closed: false });
        save(guild, state)?;
        Ok::<(), anyhow::Error>(())
    }.await;
    if let Err(e) = result {
        // Do not leave an untracked private channel after a failed setup.
        let _ = channel.delete(&ctx.http).await;
        return Err(e);
    }
    Ok(format!(
        "Your private support ticket is ready: <#{}>.",
        channel.id
    ))
}

async fn may_manage(
    ctx: &Context,
    guild: GuildId,
    channel: ChannelId,
    user: UserId,
    ticket: &Ticket,
) -> Result<bool> {
    let member = guild.member(&ctx.http, user).await?;
    Ok(member.roles.contains(&RoleId::new(ticket.support_role_id))
        || permissions(ctx, guild, user, channel)
            .await?
            .manage_channels())
}

pub async fn close(
    ctx: &Context,
    guild: GuildId,
    channel: ChannelId,
    user: UserId,
    state: &mut GuildState,
    reopen: bool,
) -> Result<String> {
    let ticket = state
        .tickets
        .get(&channel.get())
        .cloned()
        .ok_or_else(|| anyhow::anyhow!("This channel is not a NovaBot ticket."))?;
    let staff = may_manage(ctx, guild, channel, user, &ticket).await?;
    ensure!(
        staff || (!reopen && ticket.owner_id == user.get()),
        "Only the ticket owner or support staff can close it. Only support staff can reopen it."
    );
    ensure!(
        ticket.closed == reopen,
        "This ticket is already {}.",
        if reopen { "open" } else { "closed" }
    );
    if reopen {
        ensure!(
            !state
                .tickets
                .iter()
                .any(|(&id, t)| id != channel.get() && t.owner_id == ticket.owner_id && !t.closed),
            "The owner already has another open ticket."
        );
    }
    let guild_channel = channel
        .to_channel(&ctx.http)
        .await?
        .guild()
        .ok_or_else(|| anyhow::anyhow!("Ticket channel is missing."))?;
    guild_channel
        .create_permission(&ctx.http, owner_overwrite(ticket.owner_id, !reopen))
        .await?;
    state.tickets.get_mut(&channel.get()).unwrap().closed = !reopen;
    save(guild, state)?;
    // These cosmetic edits do not undo the saved ticket status if Discord rejects them.
    if let Err(e) = channel
        .edit(
            &ctx.http,
            EditChannel::new().name(format!(
                "{}-{}",
                if reopen { "ticket" } else { "closed" },
                ticket.owner_id
            )),
        )
        .await
    {
        eprintln!("Ticket rename: {}", e);
    }
    if let Err(e) = channel
        .edit_message(
            &ctx.http,
            ticket.control_message_id,
            EditMessage::new().components(vec![component_button(
                "nova:ticket:close",
                "Close ticket",
                ButtonStyle::Danger,
                !reopen,
            )]),
        )
        .await
    {
        eprintln!("Ticket button update: {}", e);
    }
    Ok(if reopen {
        "Ticket reopened."
    } else {
        "Ticket closed. Messages remain available to the owner and support staff."
    }
    .into())
}

pub async fn command(
    ctx: &Context,
    msg: &Message,
    args: &[&str],
    state: &mut GuildState,
) -> Result<()> {
    let guild = msg.guild_id.unwrap();
    match args.first().copied() {
        Some("setup") => {
            require(ctx, msg, Permissions::MANAGE_GUILD).await?;
            ensure!(args.len() == 3, "Usage: !ticket setup <category_id> @SupportRole");
            let category_id = snowflake(args[1])?;
            let support_role_id = snowflake(args[2])?;
            let category = ChannelId::new(category_id).to_channel(&ctx.http).await?.guild().ok_or_else(|| anyhow::anyhow!("Choose a server category."))?;
            ensure!(category.guild_id == guild && category.kind == ChannelType::Category, "Choose a category in this server.");
            let roles = guild.roles(&ctx.http).await?;
            ensure!(support_role_id != guild.get() && roles.contains_key(&RoleId::new(support_role_id)), "Choose an existing support role, other than @everyone.");
            ensure!(!state.reaction_roles.iter().any(|r| r.role_id == support_role_id), "Remove the reaction-role mapping for this support role first.");
            let panels = state.ticket_config.take().map(|c| c.panels).unwrap_or_default();
            state.ticket_config = Some(TicketConfig { category_id, support_role_id, panels });
            save(guild, state)?;
            say(ctx, msg.channel_id, "Tickets configured. Use !ticket panel [message] in the channel where members should open tickets.").await?;
        }
        Some("panel") => {
            require(ctx, msg, Permissions::MANAGE_GUILD).await?;
            ensure!(state.ticket_config.is_some(), "Run !ticket setup <category_id> @SupportRole first.");
            let text = if args.len() > 1 { args[1..].join(" ") } else { "Need help? Open a private ticket with the support team.".into() };
            ensure!(text.chars().count() <= 1500, "Panel message must be at most 1500 characters.");
            let panel = msg.channel_id.send_message(&ctx.http, CreateMessage::new().content(text).allowed_mentions(no_mentions())
                .components(vec![component_button("nova:ticket:open", "Open support ticket", ButtonStyle::Primary, false)])).await?;
            state.ticket_config.as_mut().unwrap().panels.insert(panel.id.get());
            if let Err(e) = save(guild, state) { let _ = panel.delete(&ctx.http).await; return Err(e); }
        }
        Some("open") => { let response = open(ctx, guild, msg.author.id, state).await?; say(ctx, msg.channel_id, response).await?; }
        Some(action @ ("close" | "reopen")) => {
            let response = close(ctx, guild, msg.channel_id, msg.author.id, state, action == "reopen").await?;
            say(ctx, msg.channel_id, response).await?;
        }
        Some("list") => {
            let mut owned: Vec<_> = state.tickets.iter().filter(|(_, t)| t.owner_id == msg.author.id.get()).collect();
            owned.sort_by_key(|(id, _)| **id);
            let text = if owned.is_empty() { "You have no saved tickets.".into() }
                else { owned.iter().rev().take(20).map(|(id, t)| format!("<#{}> — {}", id, if t.closed { "closed" } else { "open" })).collect::<Vec<_>>().join("\n") };
            say(ctx, msg.channel_id, text).await?;
        }
        Some("transcript") => {
            let ticket = state.tickets.get(&msg.channel_id.get()).ok_or_else(|| anyhow::anyhow!("Use this inside a ticket channel."))?;
            ensure!(ticket.owner_id == msg.author.id.get() || may_manage(ctx, guild, msg.channel_id, msg.author.id, ticket).await?, "Only the owner or support staff can export this ticket.");
            let mut messages = Vec::new();
            let mut before = None;
            for _ in 0..5 {
                let mut query = GetMessages::new().limit(100);
                if let Some(id) = before { query = query.before(id); }
                let batch = msg.channel_id.messages(&ctx.http, query).await?;
                before = batch.last().map(|message| message.id);
                let done = batch.len() < 100;
                messages.extend(batch);
                if done { break; }
            }
            messages.reverse();
            let mut transcript = format!("NovaBot ticket {} | Owner {}\nMost recent {} messages. Attachment links may expire.\n\n", msg.channel_id, ticket.owner_id, messages.len());
            for message in messages {
                transcript.push_str(&format!("[{}] {} ({}): {}\n", message.timestamp, message.author.name, message.author.id, message.content));
                for attachment in message.attachments { transcript.push_str(&format!("  Attachment: {}\n", attachment.url)); }
            }
            ensure!(transcript.len() <= 7 * 1024 * 1024, "This transcript is too large to upload.");
            msg.channel_id.send_message(&ctx.http, CreateMessage::new().content("Ticket transcript (up to 500 recent messages).")
                .add_file(CreateAttachment::bytes(transcript.into_bytes(), format!("ticket-{}.txt", msg.channel_id)))
                .allowed_mentions(no_mentions())).await?;
        }
        Some("delete") => {
            let ticket = state.tickets.get(&msg.channel_id.get()).ok_or_else(|| anyhow::anyhow!("Use this inside a closed ticket channel."))?;
            ensure!(ticket.closed, "Close the ticket before deleting it. Export a transcript first if you want to keep the messages.");
            ensure!(may_manage(ctx, guild, msg.channel_id, msg.author.id, ticket).await?, "Only support staff or members with Manage Channels can delete tickets.");
            msg.channel_id.delete(&ctx.http).await?;
            state.tickets.remove(&msg.channel_id.get());
            save(guild, state)?;
            crate::events::modlogs::log_action_details(ctx, guild.get(), "Ticket deleted", Some(msg.author.id.get()), None,
                "Closed ticket channel deleted by support staff", Some(msg.channel_id.get()), vec![]).await;
        }
        _ => anyhow::bail!("Usage: !ticket setup <category_id> @SupportRole, !ticket panel [text], !ticket open, !ticket close, !ticket reopen, !ticket list, !ticket transcript, !ticket delete."),
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn closing_keeps_read_access_but_removes_sending_and_threads() {
        let open = owner_overwrite(1, false);
        let closed = owner_overwrite(1, true);
        assert!(open.allow.contains(Permissions::SEND_MESSAGES));
        assert!(closed
            .allow
            .contains(Permissions::VIEW_CHANNEL | Permissions::READ_MESSAGE_HISTORY));
        assert!(!closed.allow.contains(Permissions::SEND_MESSAGES));
        assert!(closed
            .deny
            .contains(Permissions::SEND_MESSAGES | Permissions::SEND_MESSAGES_IN_THREADS));
    }
}
