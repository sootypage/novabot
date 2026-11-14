use super::{
    models::{duration, snowflake, Giveaway, GuildState, Poll},
    *,
};
use anyhow::{ensure, Result};

pub fn poll_embed(poll: &Poll) -> CreateEmbed {
    let mut embed = CreateEmbed::new()
        .title(if poll.closed {
            "Poll results"
        } else {
            "Community poll"
        })
        .description(&poll.question)
        .color(0x5865F2)
        .footer(CreateEmbedFooter::new(format!(
            "{} voters | One vote each; click again to change your vote",
            poll.votes.len()
        )));
    for (index, (option, count)) in poll.options.iter().zip(poll.counts()).enumerate() {
        embed = embed.field(
            format!("{}. {}", index + 1, option),
            format!("{} votes", count),
            false,
        );
    }
    embed.field(
        if poll.closed { "Ended" } else { "Closes" },
        format!("<t:{}:R>", poll.ends_at),
        false,
    )
}

pub fn poll_buttons(poll: &Poll) -> Vec<CreateActionRow> {
    vec![CreateActionRow::Buttons(
        poll.options
            .iter()
            .enumerate()
            .map(|(i, _)| {
                CreateButton::new(format!("nova:poll:{}", i))
                    .label(format!("Vote {}", i + 1))
                    .style(ButtonStyle::Primary)
                    .disabled(poll.closed)
            })
            .collect(),
    )]
}

pub fn giveaway_embed(giveaway: &Giveaway) -> CreateEmbed {
    let title = if giveaway.cancelled {
        "Giveaway cancelled"
    } else if giveaway.ended {
        "Giveaway results"
    } else {
        "Giveaway"
    };
    let mut embed = CreateEmbed::new()
        .title(title)
        .description(&giveaway.prize)
        .color(0xF1C40F)
        .field("Entries", giveaway.entrants.len().to_string(), true)
        .field("Winner count", giveaway.winner_count.to_string(), true)
        .field(
            if giveaway.ended { "Ended" } else { "Ends" },
            format!("<t:{}:R>", giveaway.ends_at),
            false,
        );
    if giveaway.ended && !giveaway.cancelled {
        let winners = if giveaway.winners.is_empty() {
            "No eligible entries.".to_string()
        } else {
            giveaway
                .winners
                .iter()
                .map(|id| format!("<@{}>", id))
                .collect::<Vec<_>>()
                .join(", ")
        };
        embed = embed.field("Winners", winners, false);
    }
    embed
}

pub fn giveaway_buttons(giveaway: &Giveaway) -> Vec<CreateActionRow> {
    vec![component_button(
        "nova:giveaway:join",
        "Enter / leave giveaway",
        ButtonStyle::Success,
        giveaway.ended,
    )]
}

pub async fn publish_poll(
    ctx: &Context,
    guild: GuildId,
    id: u64,
    state: &mut GuildState,
) -> Result<()> {
    let poll = state
        .polls
        .get_mut(&id)
        .ok_or_else(|| anyhow::anyhow!("Unknown poll message ID."))?;
    poll.ends_at = poll.ends_at.min(chrono::Utc::now().timestamp());
    poll.closed = true;
    poll.published = false;
    let snapshot = poll.clone();
    save(guild, state)?;
    ChannelId::new(snapshot.channel_id)
        .edit_message(
            &ctx.http,
            id,
            EditMessage::new()
                .embed(poll_embed(&snapshot))
                .components(poll_buttons(&snapshot))
                .allowed_mentions(no_mentions()),
        )
        .await?;
    state.polls.get_mut(&id).unwrap().published = true;
    save(guild, state)
}

pub async fn publish_giveaway(
    ctx: &Context,
    guild: GuildId,
    id: u64,
    state: &mut GuildState,
) -> Result<()> {
    let giveaway = state
        .giveaways
        .get_mut(&id)
        .ok_or_else(|| anyhow::anyhow!("Unknown giveaway message ID."))?;
    giveaway.ends_at = giveaway.ends_at.min(chrono::Utc::now().timestamp());
    if !giveaway.ended {
        giveaway.draw();
    }
    let snapshot = giveaway.clone();
    save(guild, state)?;
    ChannelId::new(snapshot.channel_id)
        .edit_message(
            &ctx.http,
            id,
            EditMessage::new()
                .embed(giveaway_embed(&snapshot))
                .components(giveaway_buttons(&snapshot))
                .allowed_mentions(no_mentions()),
        )
        .await?;
    state.giveaways.get_mut(&id).unwrap().published = true;
    save(guild, state)
}

pub async fn run(ctx: Context) {
    let mut interval = tokio::time::interval(std::time::Duration::from_secs(15));
    loop {
        interval.tick().await;
        if let Err(error) = tick(&ctx).await {
            eprintln!("Community timer: {:#}", error);
        }
    }
}

async fn tick(ctx: &Context) -> Result<()> {
    let manager = manager(ctx).await?;
    let _guard = manager.gate.lock().await;
    let root = crate::storage::storage_directory()?;
    if !root.exists() {
        return Ok(());
    }
    let now = chrono::Utc::now().timestamp();
    for entry in std::fs::read_dir(root)? {
        let entry = entry?;
        if !entry.file_type()?.is_dir() {
            continue;
        }
        let Ok(id) = entry.file_name().to_string_lossy().parse::<u64>() else {
            continue;
        };
        if id == 0 {
            continue;
        }
        let guild = GuildId::new(id);
        // Do not operate on saved data for servers the bot has left.
        if ctx.cache.guild(guild).is_none() {
            continue;
        }
        let mut state = match load(guild) {
            Ok(state) => state,
            Err(e) => {
                eprintln!("Community state {}: {:#}", guild, e);
                continue;
            }
        };
        let polls: Vec<_> = state
            .polls
            .iter()
            .filter(|(_, p)| !p.published && (p.closed || p.ends_at <= now))
            .map(|(&id, _)| id)
            .collect();
        let giveaways: Vec<_> = state
            .giveaways
            .iter()
            .filter(|(_, g)| !g.published && (g.ended || g.ends_at <= now))
            .map(|(&id, _)| id)
            .collect();
        for id in polls {
            if let Err(e) = publish_poll(ctx, guild, id, &mut state).await {
                eprintln!("Poll {}: {:#}", id, e);
            }
        }
        for id in giveaways {
            if let Err(e) = publish_giveaway(ctx, guild, id, &mut state).await {
                eprintln!("Giveaway {}: {:#}", id, e);
            }
        }
    }
    Ok(())
}

pub async fn poll_command(
    ctx: &Context,
    msg: &Message,
    args: &[&str],
    state: &mut GuildState,
) -> Result<()> {
    let guild = msg.guild_id.unwrap();
    if args.first() == Some(&"end") {
        ensure!(args.len() == 2, "Usage: !poll end <message_id>");
        let id = snowflake(args[1])?;
        let poll = state
            .polls
            .get(&id)
            .ok_or_else(|| anyhow::anyhow!("Unknown poll message ID."))?;
        ensure!(
            poll.creator_id == msg.author.id.get()
                || permissions(ctx, guild, msg.author.id, msg.channel_id)
                    .await?
                    .manage_guild(),
            "Only the poll creator or a server manager can end it."
        );
        publish_poll(ctx, guild, id, state).await?;
        say(
            ctx,
            msg.channel_id,
            "Poll ended; results are shown on the poll message.",
        )
        .await?;
        return Ok(());
    }
    require(ctx, msg, Permissions::MANAGE_MESSAGES).await?;
    let text = args.join(" ");
    let parts: Vec<_> = text.split('|').map(str::trim).collect();
    ensure!((4..=7).contains(&parts.len()), "Usage: !poll <duration> | <question> | <option 1> | <option 2> [| more options]. Example: !poll 1h | Game night? | Friday | Saturday");
    let seconds = duration(parts[0], 30 * 86400)?;
    ensure!(
        !parts[1].is_empty() && parts[1].chars().count() <= 500,
        "Question must be 1-500 characters."
    );
    ensure!(
        parts[2..]
            .iter()
            .all(|p| !p.is_empty() && p.chars().count() <= 80),
        "Each option must be 1-80 characters; use 2-5 options."
    );
    let poll = Poll {
        channel_id: msg.channel_id.get(),
        creator_id: msg.author.id.get(),
        question: parts[1].into(),
        options: parts[2..].iter().map(|s| s.to_string()).collect(),
        votes: Default::default(),
        ends_at: chrono::Utc::now().timestamp() + seconds as i64,
        closed: false,
        published: false,
    };
    ensure!(
        state.polls.values().filter(|p| !p.closed).count() < 25,
        "End an existing poll first (25 active polls per server)."
    );
    let message = msg
        .channel_id
        .send_message(
            &ctx.http,
            CreateMessage::new()
                .embed(poll_embed(&poll))
                .components(poll_buttons(&poll))
                .allowed_mentions(no_mentions()),
        )
        .await?;
    state.polls.insert(message.id.get(), poll);
    if let Err(e) = save(guild, state) {
        let _ = message.delete(&ctx.http).await;
        return Err(e);
    }
    Ok(())
}

pub async fn giveaway_command(
    ctx: &Context,
    msg: &Message,
    args: &[&str],
    state: &mut GuildState,
) -> Result<()> {
    let guild = require(ctx, msg, Permissions::MANAGE_GUILD).await?;
    match args.first().copied() {
        Some(action @ ("end" | "reroll" | "cancel")) => {
            ensure!(args.len() == 2, "Usage: !giveaway end|reroll|cancel <message_id>");
            let id = snowflake(args[1])?;
            let giveaway = state.giveaways.get_mut(&id).ok_or_else(|| anyhow::anyhow!("Unknown giveaway message ID."))?;
            match action {
                "cancel" => {
                    ensure!(!giveaway.ended, "This giveaway has already ended.");
                    giveaway.cancelled = true;
                    giveaway.ended = true;
                    giveaway.published = false;
                }
                "reroll" => {
                    ensure!(giveaway.ended && !giveaway.cancelled, "End the giveaway before rerolling.");
                    ensure!(giveaway.entrants.iter().any(|id| !giveaway.previous_winners.contains(id)), "No new eligible entrants remain.");
                    giveaway.draw();
                }
                _ => ensure!(!giveaway.ended, "This giveaway has already ended."),
            }
            publish_giveaway(ctx, guild, id, state).await?;
            say(ctx, msg.channel_id, "Giveaway updated; see its original message for the result.").await?;
        }
        Some("create") => {
            ensure!(args.len() >= 4, "Usage: !giveaway create <duration> <winner_count> <prize>. Example: !giveaway create 1d 2 Discord Nitro");
            let seconds = duration(args[1], 30 * 86400)?;
            let winners = args[2].parse::<usize>()?;
            ensure!((1..=10).contains(&winners), "Choose 1-10 winners.");
            let prize = args[3..].join(" ");
            ensure!(prize.chars().count() <= 500, "Prize must be at most 500 characters.");
            ensure!(state.giveaways.values().filter(|g| !g.ended).count() < 25, "End an existing giveaway first (25 active giveaways per server).");
            let giveaway = Giveaway { channel_id: msg.channel_id.get(), creator_id: msg.author.id.get(), prize, winner_count: winners, entrants: Default::default(), winners: vec![], previous_winners: Default::default(), ends_at: chrono::Utc::now().timestamp() + seconds as i64, ended: false, published: false, cancelled: false };
            let message = msg.channel_id.send_message(&ctx.http, CreateMessage::new().embed(giveaway_embed(&giveaway)).components(giveaway_buttons(&giveaway)).allowed_mentions(no_mentions())).await?;
            state.giveaways.insert(message.id.get(), giveaway);
            if let Err(e) = save(guild, state) { let _ = message.delete(&ctx.http).await; return Err(e); }
        }
        _ => anyhow::bail!("Usage: !giveaway create <duration> <winners> <prize>, or !giveaway end|reroll|cancel <message_id>."),
    }
    Ok(())
}
