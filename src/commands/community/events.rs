use std::{collections::BTreeSet, fmt::Write};

use chrono::{DateTime, NaiveDateTime, TimeZone, Utc};
use chrono_tz::Tz;
use serde::{Deserialize, Serialize};
use tokio::sync::Mutex;

use super::*;

const FILE: &str = "community_events.json";
const TIMEZONE: &str = "timezone.json";
const RSVP: &str = "novabot:event-rsvp";
static LOCK: Mutex<()> = Mutex::const_new(());

#[derive(Default, Deserialize, Serialize)]
struct State {
    next_reminder: u64,
    reminders: Vec<Reminder>,
    events: Vec<Event>,
}

#[derive(Deserialize, Serialize)]
struct Reminder {
    id: u64,
    user: UserId,
    when: i64,
    body: String,
    #[serde(default)]
    retry_after: i64,
    #[serde(default)]
    failures: u8,
}

#[derive(Deserialize, Serialize)]
struct Event {
    id: usize,
    name: String,
    when: i64,
    channel: ChannelId,
    message: MessageId,
    #[serde(default)]
    attendees: BTreeSet<UserId>,
}

fn timezone(value: &str) -> Result<Tz> {
    value.parse().map_err(|_| {
        problem("Use an IANA time zone such as Australia/Darwin, Europe/London, or UTC.")
    })
}

fn saved_zone(user: UserId) -> Result<Option<Tz>> {
    storage::load_json::<String>(user.get(), TIMEZONE)?
        .map(|value| timezone(&value))
        .transpose()
}

fn timestamp(value: &str, zone: Tz) -> Result<i64> {
    let numeric = value
        .strip_prefix("<t:")
        .and_then(|text| text.strip_suffix('>'))
        .and_then(|text| text.split(':').next())
        .unwrap_or(value);
    if let Ok(seconds) = numeric.parse::<i64>() {
        require(
            DateTime::from_timestamp(seconds, 0).is_some_and(|date| {
                date.timestamp() >= -62135596800 && date.timestamp() <= 253402300799
            }),
            "That timestamp is out of range.",
        )?;
        return Ok(seconds);
    }
    if let Ok(date) = DateTime::parse_from_rfc3339(value) {
        return Ok(date.timestamp());
    }
    let local = NaiveDateTime::parse_from_str(value, "%Y-%m-%dT%H:%M")
        .map_err(|_| problem("Use YYYY-MM-DDTHH:MM, an RFC 3339 date, or a Unix timestamp."))?;
    zone.from_local_datetime(&local)
        .single()
        .map(|date| date.timestamp())
        .ok_or_else(|| {
            problem("That local time is ambiguous or skipped. Include an explicit UTC offset.")
        })
}

async fn visible(
    command: &Invocation<'_>,
    guild: &PartialGuild,
    member: &Member,
    channel: ChannelId,
) -> bool {
    command
        .channel(channel)
        .await
        .is_ok_and(|channel| guild.user_permissions_in(&channel, member).view_channel())
}

pub(super) async fn execute(command: &Invocation<'_>, name: &str) -> Result<()> {
    if name == "timezone" {
        return match command.args {
            ["set", zone] => {
                let zone = timezone(zone)?;
                storage::save_json(command.user().get(), TIMEZONE, &zone.name())?;
                command
                    .reply(format!(
                        "Saved {zone}. Members can now look up your local time with !time @user."
                    ))
                    .await
            }
            ["clear"] => {
                storage::delete_file(command.user().get(), TIMEZONE)?;
                command.reply("Cleared your saved time zone.").await
            }
            [] => {
                command
                    .reply(saved_zone(command.user())?.map_or_else(
                        || "Usage: !timezone set Australia/Darwin · !timezone clear".into(),
                        |zone| format!("Your time zone is {zone}."),
                    ))
                    .await
            }
            _ => Err(problem(
                "Usage: !timezone set <region/city> or !timezone clear.",
            )),
        };
    }
    if name == "time" {
        let user = if command.args.is_empty() {
            command.user()
        } else {
            command.user_arg(0)?
        };
        let zone = saved_zone(user)?.ok_or_else(|| {
            problem("That member hasn't shared a time zone. Use !timezone set for your own.")
        })?;
        let local = Utc::now().with_timezone(&zone);
        return command
            .reply(format!(
                "<@{user}> · {} · {zone}",
                local.format("%a %d %b %Y, %H:%M %Z")
            ))
            .await;
    }
    if name == "timestamp" || name == "countdown" {
        let value = command.args.first().ok_or_else(|| {
            problem("Specify a date like 2027-01-30T18:00 and optionally a time zone.")
        })?;
        let zone = command
            .args
            .get(1)
            .map(|zone| timezone(zone))
            .transpose()?
            .or(saved_zone(command.user())?)
            .unwrap_or(chrono_tz::UTC);
        let seconds = timestamp(value, zone)?;
        return if name == "countdown" {
            command
                .reply(format!("<t:{seconds}:R> · <t:{seconds}:F>"))
                .await
        } else {
            command
                .reply(format!("<t:{seconds}:F> · copy: \x60<t:{seconds}:F>\x60"))
                .await
        };
    }

    let guild_id = command.guild_id()?.get();
    let _guard = LOCK.lock().await;
    let mut state: State = storage::load_json(guild_id, FILE)?.unwrap_or_default();
    match name {
        "remindme" => {
            let delay = duration(
                command.args.first().copied().unwrap_or_default(),
                365 * 86400,
            )?;
            let body = command.text(
                1,
                700,
                "Usage: !remindme 30m <message up to 700 characters>",
            )?;
            require(
                state
                    .reminders
                    .iter()
                    .filter(|reminder| reminder.user == command.user())
                    .count()
                    < 25,
                "Cancel a reminder before adding another.",
            )?;
            state.next_reminder += 1;
            let id = state.next_reminder;
            let when = now() + delay;
            state.reminders.push(Reminder {
                id,
                user: command.user(),
                when,
                body,
                retry_after: 0,
                failures: 0,
            });
            storage::save_json(guild_id, FILE, &state)?;
            command
                .private(format!("Reminder #{id} is set for <t:{when}:F>."))
                .await
        }
        "reminders" => {
            let mut description = String::new();
            for reminder in state
                .reminders
                .iter()
                .filter(|reminder| reminder.user == command.user())
            {
                let preview: String = reminder.body.chars().take(36).collect();
                let status = if reminder.failures >= 6 {
                    " (DM delivery failed)"
                } else {
                    ""
                };
                writeln!(
                    description,
                    "#{} · <t:{}:R> · {preview}{status}",
                    reminder.id, reminder.when
                )?;
            }
            command
                .private(if description.is_empty() {
                    "No reminders in this server.".into()
                } else {
                    description
                })
                .await
        }
        "reminder" => {
            require(
                command.args.first() == Some(&"cancel"),
                "Usage: !reminder cancel <id>",
            )?;
            let id: u64 = command.value(1, "Specify a reminder ID.")?;
            let before = state.reminders.len();
            state
                .reminders
                .retain(|reminder| reminder.id != id || reminder.user != command.user());
            require(before != state.reminders.len(), "Reminder not found.")?;
            storage::save_json(guild_id, FILE, &state)?;
            command.reply(format!("Cancelled reminder #{id}.")).await
        }
        _ => event(command, guild_id, &mut state).await,
    }
}

async fn event(command: &Invocation<'_>, id: u64, state: &mut State) -> Result<()> {
    let sub = command.args.first().copied();
    match sub {
        Some("create") => {
            command.require_guild(Permissions::CREATE_EVENTS).await?;
            let input = command.text(1, 300, "Usage: !event create <name> | <YYYY-MM-DDTHH:MM> [time zone]")?;
            let (name, date) = input.split_once('|').ok_or_else(|| problem("Use !event create <name> | <date/time> [time zone]."))?;
            let name = name.trim();
            require(!name.is_empty() && name.chars().count() <= 100, "Use an event name from 1 to 100 characters.")?;
            let mut date = date.split_whitespace();
            let value = date.next().ok_or_else(|| problem("Enter a date and time for the event."))?;
            let zone = date.next().map(timezone).transpose()?.or(saved_zone(command.user())?).unwrap_or(chrono_tz::UTC);
            require(date.next().is_none(), "Use a single date/time followed by an optional IANA time zone.")?;
            let when = timestamp(value, zone)?;
            require(when > now(), "Choose a future time.")?;
            let number = state.events.len() + 1;
            let channel = command.msg.channel_id;
            let event_post = message(format!("**Event #{number} · {name}**\n<t:{when}:F> · <t:{when}:R>"))
                .button(CreateButton::new(RSVP).label("Toggle RSVP").style(ButtonStyle::Primary));
            let post = channel.send_message(command.http(), event_post).await?;
            state.events.push(Event { id: number, name: name.into(), when, channel, message: post.id, attendees: BTreeSet::new() });
            if let Err(error) = storage::save_json(id, FILE, state) {
                let _ = post.delete(command.http()).await;
                return Err(error);
            }
            Ok(())
        }
        Some("next" | "attendance") => {
            let guild = command.guild().await?;
            let member = guild.member(command.http(), command.user()).await?;
            if sub == Some("next") {
                let mut upcoming: Vec<_> = state.events.iter().filter(|event| event.when > now()).collect();
                upcoming.sort_by_key(|event| event.when);
                for event in upcoming {
                    if visible(command, &guild, &member, event.channel).await {
                        return command.reply(format!("Event #{} · {} · <t:{}:F> in <#{}>.", event.id, event.name, event.when, event.channel)).await;
                    }
                }
                return command.reply("No upcoming events you can view.").await;
            }
            let number: usize = command.value(1, "Usage: !event attendance <id>")?;
            let event = state.events.iter().find(|item| item.id == number).ok_or_else(|| problem("Event not found."))?;
            require(visible(command, &guild, &member, event.channel).await, "Event not found.")?;
            let attendees: Vec<_> = event.attendees.iter().take(35).map(|user| format!("<@{user}>")).collect();
            command.reply(format!("Event #{number} · {} RSVP(s)\n{}", event.attendees.len(), attendees.join(" "))).await
        }
        _ => command.reply("Events: !event create <name> | <date/time> [time zone], !event next, !event attendance <id>.").await,
    }
}

pub(super) async fn interaction(http: &Http, interaction: &ComponentInteraction) -> Result<()> {
    if interaction.data.custom_id != RSVP {
        return Ok(());
    }
    let Some(guild) = interaction.guild_id else {
        return Ok(());
    };
    interaction
        .create_response(
            http,
            CreateInteractionResponse::Defer(
                CreateInteractionResponseMessage::new().ephemeral(true),
            ),
        )
        .await?;
    let result = update_rsvp(guild, interaction).await;
    let response = match result {
        Ok(content) => content,
        Err(error) => {
            eprintln!("Couldn't record RSVP: {error:#}");
            "Couldn't record your RSVP. Please try again."
        }
    };
    interaction
        .edit_response(http, EditInteractionResponse::new().content(response))
        .await?;
    Ok(())
}

async fn update_rsvp(guild: GuildId, interaction: &ComponentInteraction) -> Result<&'static str> {
    let _guard = LOCK.lock().await;
    let Some(mut state) = storage::load_json::<State>(guild.get(), FILE)? else {
        return Ok("This event is no longer available.");
    };
    let Some(event) = state.events.iter_mut().find(|event| {
        event.channel == interaction.channel_id
            && event.message == interaction.message.id
            && event.when > now()
    }) else {
        return Ok("This event has started or is no longer available.");
    };
    let added = event.attendees.insert(interaction.user.id);
    if !added {
        event.attendees.remove(&interaction.user.id);
    }
    storage::save_json(guild.get(), FILE, &state)?;
    Ok(if added {
        "Your RSVP was added."
    } else {
        "Your RSVP was removed."
    })
}

pub(super) async fn deliver_reminders(http: &Http, guild: u64) -> Result<()> {
    let _guard = LOCK.lock().await;
    let Some(mut state) = storage::load_json::<State>(guild, FILE)? else {
        return Ok(());
    };
    let now = now();
    let mut index = 0;
    while index < state.reminders.len() {
        let reminder = &mut state.reminders[index];
        if reminder.when > now || reminder.retry_after > now || reminder.failures >= 6 {
            index += 1;
            continue;
        }
        if reminder
            .user
            .direct_message(
                http,
                message(format!("Reminder #{} · {}", reminder.id, reminder.body)),
            )
            .await
            .is_ok()
        {
            state.reminders.remove(index);
        } else {
            reminder.failures += 1;
            reminder.retry_after = now + 300;
            index += 1;
        }
        storage::save_json(guild, FILE, &state)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn converts_local_event_times_and_rejects_ambiguous_times() {
        let darwin = timezone("Australia/Darwin").unwrap();
        assert_eq!(
            timestamp("2027-01-30T18:00", darwin).unwrap(),
            timestamp("2027-01-30T08:30:00Z", chrono_tz::UTC).unwrap()
        );
        let new_york = timezone("America/New_York").unwrap();
        assert!(timestamp("2027-11-07T01:30", new_york).is_err());
        assert!(timestamp("2027-11-07T01:30:00-04:00", new_york).is_ok());
    }
}
