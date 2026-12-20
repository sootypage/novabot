use std::fmt::Write as _;

use fastrand;
use serde::{Deserialize, Serialize};
use tokio::sync::Mutex;

use super::*;

const FILE: &str = "giveaways.json";
const EMOJI: &str = "🎉";
const MAX_ENTRANTS_PAGE: u8 = 100;
static LOCK: Mutex<()> = Mutex::const_new(());

#[derive(Default, Deserialize, Serialize)]
struct State {
    next_id: u64,
    giveaways: Vec<Giveaway>,
}

#[derive(Clone, Deserialize, Serialize)]
struct Giveaway {
    id: u64,
    channel: ChannelId,
    message: MessageId,
    ends_at: i64,
    prize: String,
    host: UserId,
    winners: usize,
    #[serde(default)]
    drawn: Vec<UserId>,
    #[serde(default)]
    ended: bool,
}

pub(super) async fn execute(command: &Invocation<'_>, name: &str) -> Result<()> {
    if !matches!(name, "giveaway" | "giveaways") {
        return Ok(());
    }

    let guild_id = command.guild_id()?.get();
    let _guard = LOCK.lock().await;
    let mut state: State = storage::load_json(guild_id, FILE)?.unwrap_or_default();

    match command
        .args
        .first()
        .copied()
        .unwrap_or("list")
        .to_lowercase()
        .as_str()
    {
        "start" => start(command, guild_id, &mut state).await,
        "end" => finish(command, guild_id, &mut state, false).await,
        "reroll" => finish(command, guild_id, &mut state, true).await,
        "list" => list(command, &state).await,
        _ => command
            .reply(
                "Giveaways: `!giveaway start #channel 1h [winners] <prize>` · \
                 `!giveaway end <id>` · `!giveaway reroll <id>` · `!giveaway list`",
            )
            .await,
    }
}

async fn start(command: &Invocation<'_>, guild_id: u64, state: &mut State) -> Result<()> {
    command.require_guild(Permissions::MANAGE_MESSAGES).await?;

    let channel = command.channel(command.channel_arg(1)?).await?;
    let delay = duration(
        command.args.get(2).copied().unwrap_or_default(),
        30 * 86400,
    )?;

    // Optional winner count: `!giveaway start #channel 1h 3 prize...`
    let (winners, prize_start) = match command
        .args
        .get(3)
        .and_then(|arg| arg.parse::<usize>().ok())
        .filter(|count| (1..=10).contains(count))
    {
        Some(count) => (count, 4),
        None => (1, 3),
    };

    let prize = command.text(
        prize_start,
        200,
        "Usage: `!giveaway start #channel 1h [winners] <prize>`",
    )?;

    state.next_id += 1;
    let id = state.next_id;
    let ends_at = now() + delay;

    let embed_text = format!(
        "🎉 **GIVEAWAY**\n\n**Prize:** {prize}\n**Winners:** {winners}\n\
         **Ends:** <t:{ends_at}:R>\n**Hosted by:** <@{}>\n\n\
         React with {EMOJI} to enter!",
        command.user()
    );

    let post = channel
        .id
        .send_message(command.http(), message(embed_text))
        .await?;

    // The 🎉 reaction is the entry ticket.
    if let Err(error) = post
        .react(
            command.http(),
            ReactionType::Unicode(EMOJI.to_string()),
        )
        .await
    {
        eprintln!("[Giveaways] Could not add entry reaction: {error:#}");
    }

    state.giveaways.push(Giveaway {
        id,
        channel: channel.id,
        message: post.id,
        ends_at,
        prize,
        host: command.user(),
        winners,
        drawn: Vec::new(),
        ended: false,
    });

    if let Err(error) = storage::save_json(guild_id, FILE, state) {
        let _ = post.delete(command.http()).await;
        return Err(error);
    }

    command
        .reply(format!("Started giveaway #{id} in <#{}>.", channel.id))
        .await
}

async fn finish(
    command: &Invocation<'_>,
    guild_id: u64,
    state: &mut State,
    reroll: bool,
) -> Result<()> {
    command.require_guild(Permissions::MANAGE_MESSAGES).await?;

    let id: u64 = command.value(1, "Usage: `!giveaway end|reroll <id>`")?;
    let index = state
        .giveaways
        .iter()
        .position(|giveaway| giveaway.id == id)
        .ok_or_else(|| problem("Giveaway not found."))?;

    require(
        state.giveaways[index].ended == reroll,
        if reroll {
            "That giveaway hasn't ended yet."
        } else {
            "That giveaway has already ended."
        },
    )?;

    if !reroll {
        state.giveaways[index].ended = true;
        state.giveaways[index].ends_at = now();
    }

    let giveaway = state.giveaways[index].clone();
    let drawn = finalize(command.http(), &giveaway, reroll).await;

    match drawn {
        Ok(winners) => {
            state.giveaways[index].drawn.extend(winners.iter().copied());
            storage::save_json(guild_id, FILE, state)?;

            if winners.is_empty() {
                command
                    .reply(format!("Giveaway #{id} ended with no valid entries."))
                    .await
            } else {
                command
                    .reply(format!(
                        "Giveaway #{id} {}. Winner{}: {}",
                        if reroll { "rerolled" } else { "ended" },
                        if winners.len() > 1 { "s" } else { "" },
                        winners
                            .iter()
                            .map(|id| format!("<@{id}>"))
                            .collect::<Vec<_>>()
                            .join(", ")
                    ))
                    .await
            }
        }
        Err(error) => {
            eprintln!("[Giveaways] Failed to finalize #{id}: {error:#}");
            Err(problem("Couldn't finalize that giveaway. Check my permissions."))
        }
    }
}

async fn list(command: &Invocation<'_>, state: &State) -> Result<()> {
    let mut description = String::new();

    for giveaway in state.giveaways.iter().filter(|giveaway| !giveaway.ended) {
        let _ = writeln!(
            description,
            "#{id} · {prize} · ends <t:{ends}:R> in <#{channel}>",
            id = giveaway.id,
            prize = giveaway.prize,
            ends = giveaway.ends_at,
            channel = giveaway.channel,
        );
    }

    if description.is_empty() {
        description.push_str("No active giveaways.");
    }

    command.reply(description).await
}

/// Collects entrants, draws winners, and announces the result in the
/// giveaway channel. Returns the newly drawn winners.
async fn finalize(
    http: &serenity::http::Http,
    giveaway: &Giveaway,
    reroll: bool,
) -> Result<Vec<UserId>> {
    let message = giveaway.channel.message(http, giveaway.message).await?;

    let entrants = message
        .reaction_users(
            http,
            ReactionType::Unicode(EMOJI.to_string()),
            Some(MAX_ENTRANTS_PAGE),
            None,
        )
        .await?;

    let mut pool: Vec<UserId> = entrants
        .iter()
        .filter(|user| !user.bot && user.id != giveaway.host)
        .map(|user| user.id)
        .collect();

    // On reroll, previously drawn winners can't win again.
    if reroll {
        pool.retain(|user| !giveaway.drawn.contains(user));
    }

    if pool.is_empty() {
        giveaway
            .channel
            .say(
                http,
                format!(
                    "🎉 Giveaway for **{}** ended with no valid entries.",
                    giveaway.prize
                ),
            )
            .await?;
        return Ok(Vec::new());
    }

    let winner_count = giveaway.winners.min(pool.len());
    let mut winners = Vec::new();

    for _ in 0..winner_count {
        let index = fastrand::usize(..pool.len());
        winners.push(pool.remove(index));
    }

    let mentions: Vec<String> = winners.iter().map(|id| format!("<@{id}>")).collect();

    giveaway
        .channel
        .say(
            http,
            format!(
                "🎉 Congratulations {}! You won **{}**!",
                mentions.join(", "),
                giveaway.prize
            ),
        )
        .await?;

    Ok(winners)
}

/// Called by the shared job loop: ends giveaways whose time is up.
pub(super) async fn deliver(http: &Arc<serenity::http::Http>, guild: u64) -> Result<()> {
    let _guard = LOCK.lock().await;
    let Some(mut state) = storage::load_json::<State>(guild, FILE)? else {
        return Ok(());
    };

    let now = now();
    let mut changed = false;

    for index in 0..state.giveaways.len() {
        if state.giveaways[index].ended || state.giveaways[index].ends_at > now {
            continue;
        }

        state.giveaways[index].ended = true;
        changed = true;

        let giveaway = state.giveaways[index].clone();
        match finalize(http, &giveaway, false).await {
            Ok(winners) => {
                state.giveaways[index].drawn.extend(winners);
            }
            Err(error) => {
                eprintln!(
                    "[Giveaways] Failed to finalize #{}: {error:#}",
                    giveaway.id
                );
            }
        }
    }

    if changed {
        storage::save_json(guild, FILE, &state)?;
    }

    Ok(())
}
