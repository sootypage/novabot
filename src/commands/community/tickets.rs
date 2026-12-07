use std::{collections::BTreeSet, fmt::Write};

use serde::{Deserialize, Serialize};
use tokio::sync::Mutex;

use super::*;

const FILE: &str = "tickets.json";
static LOCK: Mutex<()> = Mutex::const_new(());

#[derive(Default, Deserialize, Serialize)]
struct State {
    staff_role: Option<RoleId>,
    tickets: Vec<Ticket>,
    reports: Vec<Report>,
}

#[derive(Deserialize, Serialize)]
struct Ticket {
    number: usize,
    channel: ChannelId,
    owner: UserId,
    guests: BTreeSet<UserId>,
    topic: String,
    assigned: Option<UserId>,
    closed: Option<String>,
}

#[derive(Deserialize, Serialize)]
struct Report {
    number: usize,
    author: UserId,
    subject: String,
    message: String,
    resolution: Option<String>,
}

pub(super) fn is_staff_role(guild: u64, role: RoleId) -> Result<bool> {
    Ok(storage::load_json::<State>(guild, FILE)?.and_then(|state| state.staff_role) == Some(role))
}

fn staff(guild: &PartialGuild, member: &Member, role: Option<RoleId>) -> bool {
    guild_permissions(guild, member).manage_channels()
        || role.is_some_and(|role| member.roles.contains(&role))
}

fn overwrites(
    guild: GuildId,
    bot: UserId,
    staff_role: RoleId,
    ticket: &Ticket,
) -> Vec<PermissionOverwrite> {
    let read = Permissions::VIEW_CHANNEL | Permissions::READ_MESSAGE_HISTORY;
    let participate = read | Permissions::SEND_MESSAGES | Permissions::ATTACH_FILES;
    let everyone = PermissionOverwrite {
        kind: PermissionOverwriteType::Role(RoleId::new(guild.get())),
        allow: Permissions::empty(),
        deny: Permissions::VIEW_CHANNEL,
    };
    let staff = PermissionOverwrite {
        kind: PermissionOverwriteType::Role(staff_role),
        allow: participate,
        deny: Permissions::empty(),
    };
    let bot = PermissionOverwrite {
        kind: PermissionOverwriteType::Member(bot),
        allow: participate | Permissions::MANAGE_CHANNELS,
        deny: Permissions::empty(),
    };
    let mut entries = vec![everyone, staff, bot];
    entries.extend(
        std::iter::once(ticket.owner)
            .chain(ticket.guests.iter().copied())
            .map(|member| PermissionOverwrite {
                kind: PermissionOverwriteType::Member(member),
                allow: if ticket.closed.is_none() {
                    participate
                } else {
                    read
                },
                deny: if ticket.closed.is_none() {
                    Permissions::empty()
                } else {
                    Permissions::SEND_MESSAGES
                },
            }),
    );
    entries
}

async fn transcript(command: &Invocation<'_>, ticket: &Ticket) -> Result<()> {
    let mut cursor = None;
    let mut history = Vec::new();
    // Limit one export to the newest 1,000 surviving Discord messages.
    for _ in 0..10 {
        let query = GetMessages::new().limit(100);
        let query = if let Some(before) = cursor {
            query.before(before)
        } else {
            query
        };
        let page = ticket.channel.messages(command.http(), query).await?;
        cursor = page.last().map(|message| message.id);
        let finished = page.len() < 100;
        history.extend(page);
        if finished {
            break;
        }
    }
    let mut contents = format!(
        "NovaBot ticket #{}\nTopic: {}\nOwner: {}\nStatus: {}\n\n",
        ticket.number,
        ticket.topic,
        ticket.owner,
        ticket.closed.as_deref().unwrap_or("Open")
    );
    for msg in history.iter().rev() {
        writeln!(
            contents,
            "[{}] {} ({}): {}",
            msg.timestamp, msg.author.name, msg.author.id, msg.content
        )?;
        for attachment in &msg.attachments {
            writeln!(contents, "  Attachment: {}", attachment.filename)?;
        }
    }
    command
        .user()
        .direct_message(
            command.http(),
            message(format!("Transcript for ticket #{}", ticket.number)).add_file(
                CreateAttachment::bytes(
                    contents.into_bytes(),
                    format!("ticket-{}.txt", ticket.number),
                ),
            ),
        )
        .await
        .map_err(|_| {
            problem("I couldn't DM the transcript. Check your direct message settings.")
        })?;
    command
        .reply("I sent the transcript to you privately.")
        .await
}

pub(super) async fn execute(command: &Invocation<'_>, name: &str) -> Result<()> {
    if command.msg.guild_id.is_none() && matches!(name, "report" | "appeal") {
        return dm_intake(command, name).await;
    }
    let guild = command.guild().await?;
    let member = guild.member(command.http(), command.user()).await?;
    let _guard = LOCK.lock().await;
    let id = guild.id.get();
    let mut state: State = storage::load_json(id, FILE)?.unwrap_or_default();
    let sub = command
        .args
        .first()
        .copied()
        .unwrap_or_default()
        .to_ascii_lowercase();
    if name == "ticket" && sub == "setup" {
        let _role_config = super::roles::CONFIG.lock().await;
        require(
            guild_permissions(&guild, &member).manage_guild(),
            "You need Manage Server to configure tickets.",
        )?;
        let role = command.role_arg(1)?;
        require(
            role.get() != id && guild.roles.contains_key(&role),
            "Choose a staff role from this server.",
        )?;
        require(
            !super::roles::bound_to_role(id, role)? && !super::staff::is_quarantine_role(id, role)?,
            "Choose a staff role without a public or quarantine role binding.",
        )?;
        require(
            state.tickets.is_empty() || state.staff_role == Some(role),
            "The existing staff role is in use by ticket channels.",
        )?;
        state.staff_role = Some(role);
        storage::save_json(id, FILE, &state)?;
        return command
            .reply(format!(
                "Ticket staff role set to <@&{role}>. Members can use !ticket open <topic>."
            ))
            .await;
    }
    let Some(role) = state.staff_role else {
        return Err(problem(
            "Set up support first with !ticket setup @staff-role.",
        ));
    };
    let is_staff = staff(&guild, &member, Some(role));
    if name == "report" || name == "appeal" {
        return report(command, name, &sub, is_staff, guild.id, &mut state).await;
    }
    if sub == "open" {
        require(
            !state
                .tickets
                .iter()
                .any(|ticket| ticket.owner == command.user() && ticket.closed.is_none()),
            "You already have an open ticket.",
        )?;
        let topic = command.text(1, 300, "Usage: !ticket open <topic up to 300 characters>")?;
        command.msg.delete(command.http()).await?;
        let number = state.tickets.len() + 1;
        let mut ticket = Ticket {
            number,
            channel: command.msg.channel_id,
            owner: command.user(),
            guests: BTreeSet::new(),
            topic,
            assigned: None,
            closed: None,
        };
        let permissions = overwrites(guild.id, command.bot(), role, &ticket);
        let channel = guild
            .id
            .create_channel(
                command.http(),
                CreateChannel::new(format!("ticket-{number}"))
                    .kind(ChannelType::Text)
                    .permissions(permissions),
            )
            .await?;
        ticket.channel = channel.id;
        state.tickets.push(ticket);
        if let Err(error) = storage::save_json(id, FILE, &state) {
            if let Err(cleanup) = channel.id.delete(command.http()).await {
                eprintln!(
                    "Couldn't remove unrecorded ticket channel {}: {cleanup}",
                    channel.id
                );
            }
            return Err(error);
        }
        channel
            .id
            .send_message(
                command.http(),
                message(format!(
                    "Ticket #{number} · {}\nOpened by <@{}>.",
                    state.tickets[number - 1].topic,
                    command.user()
                )),
            )
            .await?;
        return command
            .reply(format!("Opened your private ticket in <#{}>.", channel.id))
            .await;
    }
    if !matches!(
        sub.as_str(),
        "claim" | "close" | "reopen" | "add" | "transfer" | "transcript"
    ) {
        return command.reply("Tickets: !ticket open <topic>, claim, close [reason], reopen <number>, add @user, transfer @staff, transcript [number].").await;
    }
    let selected = if sub == "reopen" || (sub == "transcript" && command.args.len() > 1) {
        let number: usize = command.value(1, "Provide the ticket number.")?;
        state
            .tickets
            .iter()
            .position(|ticket| ticket.number == number)
    } else {
        state
            .tickets
            .iter()
            .position(|ticket| ticket.channel == command.msg.channel_id)
    };
    let index = selected.ok_or_else(|| problem("That ticket was not found."))?;
    let ticket = &mut state.tickets[index];
    require(
        is_staff || (sub == "close" && ticket.owner == command.user()),
        "Only support staff can do that.",
    )?;
    let response = match sub.as_str() {
        "transcript" => return transcript(command, ticket).await,
        "claim" => {
            require(
                ticket.closed.is_none() && ticket.assigned.is_none(),
                "This ticket is closed or already claimed.",
            )?;
            ticket.assigned = Some(command.user());
            format!(
                "Ticket #{} assigned to <@{}>.",
                ticket.number,
                command.user()
            )
        }
        "transfer" => {
            require(
                ticket.closed.is_none(),
                "Reopen the ticket before transferring it.",
            )?;
            let target = guild.member(command.http(), command.user_arg(1)?).await?;
            require(
                staff(&guild, &target, Some(role)) && !target.user.bot,
                "Choose a member of the support team.",
            )?;
            ticket.assigned = Some(target.user.id);
            format!(
                "Ticket #{} transferred to <@{}>.",
                ticket.number, target.user.id
            )
        }
        _ => {
            let mut channel = command.channel(ticket.channel).await?;
            match sub.as_str() {
                "close" => {
                    require(ticket.closed.is_none(), "This ticket is already closed.")?;
                    ticket.closed = Some(command.reason(1));
                }
                "reopen" => {
                    require(ticket.closed.is_some(), "This ticket is already open.")?;
                    ticket.closed = None;
                }
                "add" => {
                    require(
                        ticket.closed.is_none(),
                        "Reopen the ticket before adding guests.",
                    )?;
                    let guest = guild.member(command.http(), command.user_arg(1)?).await?;
                    require(
                        !guest.user.bot && guest.user.id != ticket.owner,
                        "Choose another human member.",
                    )?;
                    require(
                        ticket.guests.len() < 30,
                        "This ticket already has 30 guests.",
                    )?;
                    ticket.guests.insert(guest.user.id);
                }
                _ => unreachable!(),
            }
            channel
                .edit(
                    command.http(),
                    EditChannel::new().permissions(overwrites(
                        guild.id,
                        command.bot(),
                        role,
                        ticket,
                    )),
                )
                .await?;
            format!(
                "Updated ticket #{} in <#{}>.",
                ticket.number, ticket.channel
            )
        }
    };
    storage::save_json(id, FILE, &state)?;
    command.reply(response).await
}

async fn dm_intake(command: &Invocation<'_>, name: &str) -> Result<()> {
    let usage = format!("DM usage: !{name} server <server ID> <details>. Use !report server <server ID> status <number> to check a report.");
    require(command.args.first() == Some(&"server"), &usage)?;
    let guild_id: u64 = command.value(1, &usage)?;
    require(guild_id != 0, &usage)?;
    let guild_id = GuildId::new(guild_id);
    let command = Invocation::new(command.ctx, command.msg, &command.args[2..]);
    let sub = command
        .args
        .first()
        .copied()
        .unwrap_or_default()
        .to_ascii_lowercase();
    require(
        name == "appeal" || sub == "status" || command.user_arg(0).is_ok(),
        &usage,
    )?;
    if name == "report" && sub != "status" {
        guild_id
            .member(command.http(), command.user())
            .await
            .map_err(|_| problem("You must belong to the server to report another member."))?;
    }
    let _guard = LOCK.lock().await;
    let mut state: State = storage::load_json(guild_id.get(), FILE)?.unwrap_or_default();
    require(
        state.staff_role.is_some(),
        "That server hasn't configured NovaBot support.",
    )?;
    report(&command, name, &sub, false, guild_id, &mut state).await
}

async fn report(
    command: &Invocation<'_>,
    name: &str,
    sub: &str,
    is_staff: bool,
    guild: GuildId,
    state: &mut State,
) -> Result<()> {
    if name == "report" {
        match sub {
            "status" | "view" | "resolve" => {
                let number: usize = command.value(1, "Specify a report number.")?;
                let entry = state
                    .reports
                    .iter_mut()
                    .find(|entry| entry.number == number)
                    .ok_or_else(|| problem("Report not found."))?;
                if sub == "status" {
                    require(
                        is_staff || entry.author == command.user(),
                        "Report not found.",
                    )?;
                    return command
                        .private(format!(
                            "Report #{number} · {}",
                            if entry.resolution.is_some() {
                                "Reviewed"
                            } else {
                                "Pending"
                            }
                        ))
                        .await;
                }
                require(is_staff, "Only support staff can do that.")?;
                if sub == "view" {
                    return command
                        .private(format!(
                            "Report #{number}\nReporter: {}\n{}\n{}\nResolution: {}",
                            entry.author,
                            entry.subject,
                            entry.message,
                            entry.resolution.as_deref().unwrap_or("Pending")
                        ))
                        .await;
                }
                let resolution = command.text(2, 300, "Usage: !report resolve <number> <note>")?;
                command.msg.delete(command.http()).await?;
                entry.resolution = Some(resolution);
                storage::save_json(guild.get(), FILE, state)?;
                return command
                    .reply(format!("Report #{number} marked reviewed."))
                    .await;
            }
            "inbox" => {
                require(is_staff, "Only support staff can do that.")?;
                let pending: Vec<_> = state
                    .reports
                    .iter()
                    .rev()
                    .filter(|report| report.resolution.is_none())
                    .take(20)
                    .map(|report| format!("#{} · {}", report.number, report.subject))
                    .collect();
                return command
                    .private(if pending.is_empty() {
                        "No pending reports.".into()
                    } else {
                        pending.join("\n")
                    })
                    .await;
            }
            _ => {}
        }
    }
    let (subject, message) = if name == "appeal" {
        let number = command.value(0, "Usage: !appeal <case> <message>")?;
        let case_ = super::moderation::get_case(guild.get(), number)
            .map_err(|_| problem("This case is not available for appeal."))?;
        require(
            case_.target == Some(command.user().get()),
            "This case is not available for appeal.",
        )?;
        (
            format!("Appeal of case #{}", case_.number),
            command.text(1, 800, "Write an appeal of up to 800 characters.")?,
        )
    } else {
        let target = command.user_arg(0)?;
        require(target != command.user(), "Choose another member to report.")?;
        guild
            .member(command.http(), target)
            .await
            .map_err(|_| problem("Choose a current member of the server."))?;
        (
            format!("Member report about {}", target.get()),
            command.text(1, 800, "Usage: !report @user <reason up to 800 characters>")?,
        )
    };
    if command.msg.guild_id.is_some() {
        command.msg.delete(command.http()).await?;
    }
    let number = state.reports.len() + 1;
    state.reports.push(Report {
        number,
        author: command.user(),
        subject,
        message,
        resolution: None,
    });
    storage::save_json(guild.get(), FILE, state)?;
    if command.msg.guild_id.is_none() {
        command
            .reply(format!(
                "Report #{number} submitted. Check it with !report server {guild} status {number}."
            ))
            .await
    } else {
        command.reply(format!("Report #{number} submitted. Use !report status {number} to check its status privately.")).await
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ticket_overwrites_keep_guests_read_only_on_close() {
        let guild = GuildId::new(1);
        let guest = UserId::new(5);
        let mut ticket = Ticket {
            number: 1,
            channel: ChannelId::new(6),
            owner: UserId::new(4),
            guests: BTreeSet::from([guest]),
            topic: "Test".into(),
            assigned: None,
            closed: None,
        };
        let bot = UserId::new(2);
        let staff = RoleId::new(3);
        let open = overwrites(guild, bot, staff, &ticket);
        assert!(open.iter().any(|entry| entry.kind
            == PermissionOverwriteType::Role(RoleId::new(1))
            && entry.deny.view_channel()));
        assert!(open
            .iter()
            .any(|entry| entry.kind == PermissionOverwriteType::Member(guest)
                && entry.allow.send_messages()));
        ticket.closed = Some("Closed".into());
        let closed = overwrites(guild, bot, staff, &ticket);
        assert!(closed
            .iter()
            .any(|entry| entry.kind == PermissionOverwriteType::Member(guest)
                && entry.allow.view_channel()
                && entry.deny.send_messages()));
    }
}
