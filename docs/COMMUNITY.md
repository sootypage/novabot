# Community features and moderation

Restart NovaBot with `start.bat` on Windows or `bash start.sh` on Ubuntu. These
scripts rebuild the current release before starting it. In Discord, use `!help`
for categories or `!help tickets`, `!help reactionroles`, `!help giveaways`,
`!help polls`, `!help moderation`, and `!help security` for full command details.
The `,`, `.`, and `?` prefixes work too.

## Discord setup

Keep **Message Content Intent** and **Server Members Intent** enabled for your bot
in the Discord Developer Portal. The program also requests message reaction events.

| Feature | Bot permissions |
| --- | --- |
| All commands and buttons | View Channels, Send Messages, Embed Links, Read Message History |
| Tickets | Manage Channels; Attach Files for transcripts |
| Reaction roles | Manage Roles, Add Reactions; bot role above assignable roles |
| Automatic moderation | Manage Messages, Moderate Members; bot role above affected members |
| Channel locks and slowmode | Manage Channels |

New command switches are available under **Community and Moderation** on the
dashboard's Commands page. Disabling a community feature also disables its buttons
and reaction-role assignments. Existing polls and giveaways still finish on time.

## Tickets

Create a category in Discord and a support role. Enable Developer Mode in Discord
to copy the category's ID. As a member with **Manage Server**, run:

```text
!ticket setup 123456789012345678 @Support
!ticket panel Need help? Open a support ticket below.
```

Members click **Open support ticket**, or use `!ticket open`. Each member may have
one open ticket. New channels are visible to the owner, the configured support
role, the bot, and server administrators. A closed ticket keeps its messages and
read access, but stops the owner from sending. An owner with administrative
permissions can bypass Discord channel restrictions.

Inside a ticket:

| Command | Who can use it |
| --- | --- |
| `!ticket close` or Close ticket button | Owner, support role, or Manage Channels |
| `!ticket reopen` | Support role or Manage Channels |
| `!ticket transcript` | Owner, support role, or Manage Channels |
| `!ticket delete` | Support role or Manage Channels, after closing |

`!ticket list` shows your most recent tickets. Transcript exports contain up to
500 recent messages as a text attachment; attachment URLs may expire. Export and
download a transcript before deleting a channel if you need to retain it.
Deleting a ticket permanently removes its messages. If staff manually delete an
open channel, its owner can open a replacement ticket.

## Reaction roles

As a member with **Manage Roles**, post a panel:

```text
!reactionrole panel React with the matching emoji to choose your game role.
```

Copy the panel ID from the bot's response, then add a mapping:

```text
!reactionrole add #roles 123456789012345678 🎮 @Gamer
!reactionrole list
```

Adding the reaction grants the role; removing it revokes the role. Both Unicode
and custom server emoji work. One mapping per role is allowed to avoid conflicting
removals. Use `!reactionrole remove <message_id> <emoji>` to remove a mapping;
roles already assigned to members are kept.

The bot and configuring member must have higher roles than the assignable role.
Managed roles, @everyone, roles with staff permissions, and ticket support roles
are blocked. The bot rechecks roles before assignments, so adding staff permissions
to a mapped role does not make it self-assignable. Review any channel-specific
access you grant to member roles. Reactions made before setup or while the bot is
offline are not reconciled automatically; remove and add the reaction again.

## Giveaways

Members with **Manage Server** can run:

```text
!giveaway create 1d 2 Discord Nitro
!giveaway end <message_id>
!giveaway reroll <message_id>
!giveaway cancel <message_id>
```

Members click **Enter / leave giveaway** to toggle their single entry. Choose
1-10 winners, with durations from 1 second to 30 days (`s`, `m`, `h`, or `d`).
Winners are randomly drawn without duplicates from saved entrants; entrants may
have left the server after entering. A reroll excludes all previous winners and
can produce fewer winners when there are insufficient new entrants. Cancellation
ends an active giveaway without a draw. Results replace the original message.

## Polls

Members with **Manage Messages** can create polls:

```text
!poll 1h | When should game night be? | Friday | Saturday | Sunday
```

Use 2-5 options, separated by `|`, and a duration up to 30 days. Members click a
numbered option button to vote, with one changeable vote per member. Results are
shown on the original message. Votes are saved with member IDs, so these are not
anonymous polls. The creator or a member with **Manage Server** can end a poll
early with `!poll end <message_id>`.

## Moderation and security

```text
!timeout @member 10m Repeated spam
!untimeout @member Issue resolved
!lock
!unlock
!security setup #security-logs
!security antispam on
!security antiraid on
!security status
```

Timeout commands need **Moderate Members**, and both moderator and bot roles must
be above the target. Durations are capped at 28 days. Channel locks need **Manage
Channels**, change @everyone's sending permissions, and save those permissions for
restoration on unlock. Explicit role/member overwrites and administrators can
still send. Unlocking preserves unrelated permission changes made during the lock.

Anti-spam deletes triggering messages and attempts a 10-minute timeout for:

- Six messages from one member in eight seconds, across server channels.
- Four copies of the same message (at least five bytes long) in twenty seconds.
- Eight or more user/role mentions in a message.

Server owners, administrators and members with **Manage Messages** are exempt from
spam rules. Configured user/role exemptions apply to all security scanning.
`!security unexemptuser @member` and `!security unexemptrole @role` remove exemptions.

Anti-raid detects ten joins in thirty seconds, then applies 10-minute timeouts to
the triggering arrival and new arrivals during a 5-minute quarantine window. A
continuing join flood extends the window. Bot accounts and configured exemptions
are excluded. Existing members are not retroactively timed out. The in-memory
spam/join windows reset when the bot restarts. Both protections are off by default.

Blocked words, links and scam images are also scanned after message edits.
Security commands from members with Manage Server bypass scanning so a blocked
word cannot prevent its own removal. Ordinary members cannot use that bypass.
Security logs report failed deletion/timeout attempts without blocking the other
actions. The anti-nuke toggle was previously only a stored flag; enforcement is
unavailable, and the dashboard now labels it accordingly.

## Persistence and recovery

Community settings, ticket ownership, role mappings, votes, entries, selected
winners and lock restoration data are stored per server in:

```text
<running executable directory>/storage/<server_id>/community.json
```

Writes replace the state file atomically. Button actions, reaction events, commands
and timer updates are serialized to avoid overwriting concurrent changes. Polls
and giveaways check deadlines every 15 seconds while online; overdue items finish
after reconnecting. A selected giveaway draw is saved before publishing, so a
failed Discord update retries the same draw. The bot needs access to edit the
original messages. Deleted messages or missing permissions are reported in the
console. Back up the complete storage directory when moving between debug/release
executables or hosts; each executable directory otherwise has separate storage.
