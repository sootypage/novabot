# Economy, leveling and reward-role setup

Start the updated project with `start.bat` (Windows) or `bash start.sh` (Ubuntu).
Open the dashboard, select your server, and choose **Economy** or **Leveling &
roles**. Both sections now have working controls and real statistics. New links
and cards are available on the server overview.

## Level 1 gets a role, level 2 gets another

1. Create the reward roles in Discord, for example Newcomer, Regular and Veteran.
2. Give NovaBot **Manage Roles** and move its highest role above the reward roles.
3. Open **Dashboard → your server → Leveling & roles**.
4. Under **Level reward roles**, enter `1`, select Newcomer, and save.
5. Repeat for level `2` → Regular, level `5` → Veteran, or your own milestones.
6. Leave **Keep all earned reward roles** checked for cumulative rewards. Uncheck
   it to keep only the highest earned reward role that NovaBot manages.

Milestones can be updated or removed individually. Up to 50 milestones are
supported, at levels 1-10000, with a different role for each. Ordinary member roles
are eligible; managed, administrator, moderation and ticket-support roles are
blocked. The dropdown only shows roles below the bot and configuring member
(the server owner is exempt from the member hierarchy check).

Existing members receive newly configured rewards on their next message, even if
their XP cooldown has not expired. Running `!rank` for yourself also retries role
assignment. Failed higher-role grants keep lower earned roles and are retried;
check console errors for deleted roles or missing permissions. Roles that a member
already had manually are not treated as roles NovaBot granted. In cumulative mode,
removing a milestone keeps already granted roles. Highest-only mode can remove
previously bot-granted rewards that are no longer desired.

The same dashboard page lets you configure:

- Enable/disable XP and automatic rewards.
- Minimum/maximum XP per eligible message, from 0 to 1000.
- XP cooldown, from 15 to 3600 seconds.
- Level-up announcements and the destination channel.
- Cumulative versus highest-only role rewards.
- A real server XP leaderboard and message counts.

The default XP rate is 10-25 per minute. Level thresholds are `100 × level²`:
level 1 requires 100 XP, level 2 requires 400, and level 5 requires 2500.
Messages handled by moderation do not award XP.

```text
!rank
!level @member
!levelroles
!xpleaderboard
!help leveling
```

## Economy dashboard

**Economy** now shows registered members, wallet circulation, bank savings, shop
listings, a wealth leaderboard and recent activity. Management forms let you:

- Rename the currency and change its symbol.
- Set daily, streak, weekly, monthly and work payouts.
- Change work and gathering cooldowns.
- Enable/disable wager games and set the maximum bet.
- Enable/disable fictional crime and member robbery (off by default).
- Set the percentage paid when members resell items.
- Add/update shop listings, or disable them without removing owned items.
- Add, remove or set a member's wallet/bank balance, with a recorded reason.

Use Discord Developer Mode to copy member IDs for balance adjustments. Balance
changes require the member to be in this server. Management permissions are
rechecked against current Discord roles, and each saved form is protected against
cross-site submission. The Commands page also has switches for individual new
commands and aliases respect the same switch as their main command.

## New and expanded economy commands

| Commands | What they do |
| --- | --- |
| `!daily` | Daily claim with a streak bonus; claim after 24 hours and before 48 hours to continue the streak |
| `!weekly`, `!monthly` | Extra rewards with 7-day and 30-day cooldowns |
| `!jobs`, `!job builder`, `!job chef`, `!job developer` | Choose a cosmetic job title |
| `!work` | Complete shifts; each 10 shifts adds 5% payout, capped at +100% |
| `!fish`, `!mine`, `!hunt` | Gathering activities with separate configurable cooldowns |
| `!shop [page]` | Browse shop IDs and prices |
| `!buy <item_id> [quantity]` | Buy 1-100 items at a time |
| `!sell <item_id> [quantity\|all]` | Resell owned items at the configured percentage of current retail price |
| `!inventory [@member]` | View owned items |
| `!profile [@member]` | View balances, job, streak, work experience and economy statistics |
| `!quests`, `!quests claim` | Daily work, gathering and payment goals, with one claim per completed goal |
| `!cooldowns` | See remaining cooldowns |
| `!coinflip heads\|tails <amount>` | 50% chance; a win returns twice the stake |
| `!slots <amount>` | Three matching symbols pay 5×; one pair pays 2×; otherwise zero |
| `!crime` | Optional hourly fictional heist with rewards or a wallet fine |
| `!rob @member` / `!steal @member` | Optional wallet robbery, with victim/attacker cooldowns and padlock protection |
| `!balance`, `!pay`, `!give`, `!deposit`, `!withdraw`, `!leaderboard` | Existing commands now use the same server-specific balances as the dashboard |

`all` and `half` are supported for banking, payments and wagers, subject to wager
limits. Game payouts include the original stake; coins are virtual and cannot be
redeemed for money. Bank funds are protected from robberies. Failed crime/robbery
attempts cannot take a wallet below zero. Each wallet and bank is capped at one
trillion coins for new operations; legacy values are preserved rather than cut.

Default daily streak bonuses increase for the first seven days. Quests reset at
midnight UTC: five work shifts pay 500, five gathering activities pay 500, and one
payment pays 250. Collect completed rewards with `!quests claim`.

The default shop has permanent fishing_rod, pickaxe and hunting_bow tools, which
double the corresponding activity payout. Extra copies do not stack. A padlock is
consumed to block one robbery. Other custom items are collectibles; they do not
assign Discord roles. Disabling an item stops purchases but still allows resales.

Full command help is available with `!help economy`, `!help shop`, `!help games`
and `!help leveling`.

## Existing balances and XP

Old economy commands stored global user balances, while the old leaderboard used
a different guild file. Old XP was global too. New records are isolated per server:

```text
<executable directory>/storage/<server_id>/economy_v2.json
<executable directory>/storage/<server_id>/leveling_v2.json
```

On first use in each server, a member's legacy global balances, inventory,
cooldowns and XP are copied into that server's new records. Legacy guild balances
are also imported; actual global command balances take precedence if both exist.
This is a separate starting copy in each server, since legacy files did not record
which server earned the coins or XP. The copies diverge independently afterward.
Members who have not used the new system may not appear in the new leaderboards
yet. Old files are retained and are not overwritten by new progress.

All balance changes, purchases, payments and dashboard edits use serialized atomic
transactions. A failed operation does not commit half a payment, and malformed
JSON produces an error instead of silently resetting data. The same approach is
used for leveling settings and XP. Back up the complete `storage/` directory when
moving to another executable directory or host. Debug and release builds have
different adjacent storage folders unless you copy the data across.
