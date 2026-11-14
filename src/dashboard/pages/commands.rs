use axum::{
    extract::{Path, State},
    http::HeaderMap,
    response::{Html, IntoResponse, Redirect, Response},
};

use serde::Deserialize;

use crate::{
    commands::server::commands::CommandSettings,
    dashboard::{
        helpers::{bot_is_in_guild, get_session, get_user_guild},
        state::DashboardState,
    },
    storage,
};

#[derive(Debug, Deserialize)]
pub struct CommandsForm {
    pub weekly: Option<String>,
    pub monthly: Option<String>,
    pub jobs: Option<String>,
    pub job: Option<String>,
    pub fish: Option<String>,
    pub mine: Option<String>,
    pub hunt: Option<String>,
    pub shop: Option<String>,
    pub buy: Option<String>,
    pub sell: Option<String>,
    pub inventory: Option<String>,
    pub profile: Option<String>,
    pub crime: Option<String>,
    pub coinflip: Option<String>,
    pub slots: Option<String>,
    pub quests: Option<String>,
    pub cooldowns: Option<String>,
    pub levelroles: Option<String>,

    pub ticket: Option<String>,
    pub reactionrole: Option<String>,
    pub giveaway: Option<String>,
    pub poll: Option<String>,
    pub timeout: Option<String>,
    pub untimeout: Option<String>,
    pub lock: Option<String>,
    pub unlock: Option<String>,
    pub clear: Option<String>,
    pub slowmode: Option<String>,

    pub ban: Option<String>,
    pub kick: Option<String>,
    pub unban: Option<String>,
    pub warn: Option<String>,
    pub warnings: Option<String>,

    pub help: Option<String>,
    pub ping: Option<String>,
    pub serverinfo: Option<String>,
    pub userinfo: Option<String>,
    pub botinfo: Option<String>,
    pub settings: Option<String>,

    pub verify: Option<String>,
    pub security: Option<String>,

    pub join: Option<String>,
    pub leave: Option<String>,
    pub play: Option<String>,
    pub skip: Option<String>,
    pub pause: Option<String>,
    pub resume: Option<String>,
    pub stop: Option<String>,
    pub queue: Option<String>,
    pub nowplaying: Option<String>,
    pub volume: Option<String>,
    pub playlist: Option<String>,

    pub balance: Option<String>,
    pub pay: Option<String>,
    pub daily: Option<String>,
    pub work: Option<String>,
    pub deposit: Option<String>,
    pub withdraw: Option<String>,
    pub leaderboard: Option<String>,
    pub economy: Option<String>,
    pub gamble: Option<String>,
    pub give: Option<String>,
    pub steal: Option<String>,

    pub rank: Option<String>,
    pub level: Option<String>,
    pub xpleaderboard: Option<String>,
}

pub async fn page(
    State(state): State<DashboardState>,
    Path(guild_id): Path<String>,
    headers: HeaderMap,
) -> Response {
    let session = match get_session(&headers, &state) {
        Some(session) => session,
        None => return Redirect::to("/login").into_response(),
    };

    if get_user_guild(&session, &guild_id).is_none() {
        return Html("<h1>❌ You don't have permission to manage this server.</h1>")
            .into_response();
    }

    if !bot_is_in_guild(&state, &guild_id).await {
        return Html("<h1>❌ NovaBot is not installed.</h1>").into_response();
    }

    let id = match guild_id.parse::<u64>() {
        Ok(id) => id,
        Err(_) => {
            return Html("<h1>❌ Invalid server ID.</h1>").into_response();
        }
    };

    let settings: CommandSettings = match storage::load_json(id, "commands.json") {
        Ok(Some(settings)) => settings,
        _ => CommandSettings::default(),
    };

    fn checked(value: bool) -> &'static str {
        if value {
            "checked"
        } else {
            ""
        }
    }

    let additional_commands = [
        ("weekly", settings.weekly),
        ("monthly", settings.monthly),
        ("jobs", settings.jobs),
        ("job", settings.job),
        ("fish", settings.fish),
        ("mine", settings.mine),
        ("hunt", settings.hunt),
        ("shop", settings.shop),
        ("buy", settings.buy),
        ("sell", settings.sell),
        ("inventory", settings.inventory),
        ("profile", settings.profile),
        ("crime", settings.crime),
        ("coinflip", settings.coinflip),
        ("slots", settings.slots),
        ("quests", settings.quests),
        ("cooldowns", settings.cooldowns),
        ("levelroles", settings.levelroles),
        ("ticket", settings.ticket),
        ("reactionrole", settings.reactionrole),
        ("giveaway", settings.giveaway),
        ("poll", settings.poll),
        ("timeout", settings.timeout),
        ("untimeout", settings.untimeout),
        ("lock", settings.lock),
        ("unlock", settings.unlock),
        ("clear", settings.clear),
        ("slowmode", settings.slowmode),
    ].iter().map(|(name, enabled)| format!(
        "<div class=\"command\"><label><span>!{}</span><input type=\"checkbox\" name=\"{}\" {}></label></div>", name, name, checked(*enabled)
    )).collect::<String>();

    let html = format!(
        r#"
<!DOCTYPE html>
<html lang="en">
<head>
    <meta charset="UTF-8">
    <meta name="viewport" content="width=device-width, initial-scale=1.0">

    <title>Commands - NovaBot</title>

    <style>
        * {{
            box-sizing: border-box;
        }}

        body {{
            margin: 0;
            background: #0f172a;
            color: white;
            font-family: Arial, sans-serif;
        }}

        .container {{
            max-width: 950px;
            margin: 40px auto;
            padding: 20px;
        }}

        .card {{
            background: #1e293b;
            border: 1px solid #334155;
            border-radius: 16px;
            padding: 28px;
        }}

        .category {{
            margin-top: 25px;
            background: #111827;
            padding: 20px;
            border-radius: 12px;
        }}

        .command {{
            padding: 12px 0;
            border-bottom: 1px solid #334155;
        }}

        .command:last-child {{
            border-bottom: 0;
        }}

        label {{
            display: flex;
            justify-content: space-between;
            align-items: center;
            gap: 15px;
        }}

        input[type="checkbox"] {{
            width: 19px;
            height: 19px;
            accent-color: #2563eb;
            cursor: pointer;
        }}

        button {{
            margin-top: 25px;
            padding: 12px 20px;
            background: #2563eb;
            color: white;
            border: 0;
            border-radius: 8px;
            cursor: pointer;
            font-size: 15px;
        }}

        button:hover {{
            background: #1d4ed8;
        }}

        a {{
            color: #93c5fd;
            text-decoration: none;
        }}

        a:hover {{
            text-decoration: underline;
        }}

        h1 {{
            margin-bottom: 10px;
        }}

        .description {{
            color: #cbd5e1;
        }}

        @media (max-width: 600px) {{
            .container {{
                margin: 10px auto;
                padding: 10px;
            }}

            .card {{
                padding: 16px;
            }}

            .category {{
                padding: 14px;
            }}
        }}
    </style>
</head>

<body>
<div class="container">
<div class="card">

    <a href="/server/{}">← Back to Server</a>

    <h1>⚡ NovaBot Commands</h1>

    <p class="description">
        Enable or disable commands for this server.
        Unchecked commands will be disabled if the bot's command dispatcher
        enforces these settings.
    </p>

    <form method="post">

        <div class="category">
            <h2>🛡️ Moderation</h2>

            <div class="command">
                <label><span>!ban</span>
                    <input type="checkbox" name="ban" {}>
                </label>
            </div>

            <div class="command">
                <label><span>!kick</span>
                    <input type="checkbox" name="kick" {}>
                </label>
            </div>

            <div class="command">
                <label><span>!unban</span>
                    <input type="checkbox" name="unban" {}>
                </label>
            </div>

            <div class="command">
                <label><span>!warn</span>
                    <input type="checkbox" name="warn" {}>
                </label>
            </div>

            <div class="command">
                <label><span>!warnings</span>
                    <input type="checkbox" name="warnings" {}>
                </label>
            </div>
        </div>

        <div class="category">
            <h2>ℹ️ Server</h2>

            <div class="command">
                <label><span>!help</span>
                    <input type="checkbox" name="help" {}>
                </label>
            </div>

            <div class="command">
                <label><span>!ping</span>
                    <input type="checkbox" name="ping" {}>
                </label>
            </div>

            <div class="command">
                <label><span>!serverinfo</span>
                    <input type="checkbox" name="serverinfo" {}>
                </label>
            </div>

            <div class="command">
                <label><span>!userinfo</span>
                    <input type="checkbox" name="userinfo" {}>
                </label>
            </div>

            <div class="command">
                <label><span>!botinfo</span>
                    <input type="checkbox" name="botinfo" {}>
                </label>
            </div>

            <div class="command">
                <label><span>!settings</span>
                    <input type="checkbox" name="settings" {}>
                </label>
            </div>
        </div>

        <div class="category">
            <h2>✅ Verification</h2>

            <div class="command">
                <label><span>!verify</span>
                    <input type="checkbox" name="verify" {}>
                </label>
            </div>
        </div>

        <div class="category">
            <h2>🔒 Security</h2>

            <div class="command">
                <label><span>!security</span>
                    <input type="checkbox" name="security" {}>
                </label>
            </div>
        </div>

        <div class="category">
            <h2>🎵 Music</h2>

            <div class="command">
                <label><span>!join</span>
                    <input type="checkbox" name="join" {}>
                </label>
            </div>

            <div class="command">
                <label><span>!leave</span>
                    <input type="checkbox" name="leave" {}>
                </label>
            </div>

            <div class="command">
                <label><span>!play</span>
                    <input type="checkbox" name="play" {}>
                </label>
            </div>

            <div class="command">
                <label><span>!skip</span>
                    <input type="checkbox" name="skip" {}>
                </label>
            </div>

            <div class="command">
                <label><span>!pause</span>
                    <input type="checkbox" name="pause" {}>
                </label>
            </div>

            <div class="command">
                <label><span>!resume</span>
                    <input type="checkbox" name="resume" {}>
                </label>
            </div>

            <div class="command">
                <label><span>!stop</span>
                    <input type="checkbox" name="stop" {}>
                </label>
            </div>

            <div class="command">
                <label><span>!queue</span>
                    <input type="checkbox" name="queue" {}>
                </label>
            </div>

            <div class="command">
                <label><span>!nowplaying</span>
                    <input type="checkbox" name="nowplaying" {}>
                </label>
            </div>

            <div class="command">
                <label><span>!volume</span>
                    <input type="checkbox" name="volume" {}>
                </label>
            </div>

            <div class="command">
                <label><span>!playlist</span>
                    <input type="checkbox" name="playlist" {}>
                </label>
            </div>
        </div>

        <div class="category">
            <h2>💰 Economy</h2>

            <div class="command">
                <label><span>!balance</span>
                    <input type="checkbox" name="balance" {}>
                </label>
            </div>

            <div class="command">
                <label><span>!pay</span>
                    <input type="checkbox" name="pay" {}>
                </label>
            </div>

            <div class="command">
                <label><span>!daily</span>
                    <input type="checkbox" name="daily" {}>
                </label>
            </div>

            <div class="command">
                <label><span>!work</span>
                    <input type="checkbox" name="work" {}>
                </label>
            </div>

            <div class="command">
                <label><span>!deposit</span>
                    <input type="checkbox" name="deposit" {}>
                </label>
            </div>

            <div class="command">
                <label><span>!withdraw</span>
                    <input type="checkbox" name="withdraw" {}>
                </label>
            </div>

            <div class="command">
                <label><span>!leaderboard</span>
                    <input type="checkbox" name="leaderboard" {}>
                </label>
            </div>

            <div class="command">
                <label><span>!economy</span>
                    <input type="checkbox" name="economy" {}>
                </label>
            </div>

            <div class="command">
                <label><span>!gamble</span>
                    <input type="checkbox" name="gamble" {}>
                </label>
            </div>

            <div class="command">
                <label><span>!give</span>
                    <input type="checkbox" name="give" {}>
                </label>
            </div>

            <div class="command">
                <label><span>!steal</span>
                    <input type="checkbox" name="steal" {}>
                </label>
            </div>
        </div>

        <div class="category">
            <h2>📊 Leveling</h2>

            <div class="command">
                <label><span>!rank</span>
                    <input type="checkbox" name="rank" {}>
                </label>
            </div>

            <div class="command">
                <label><span>!level</span>
                    <input type="checkbox" name="level" {}>
                </label>
            </div>

            <div class="command">
                <label><span>!xpleaderboard</span>
                    <input type="checkbox" name="xpleaderboard" {}>
                </label>
            </div>
        </div>

        <div class="category"><h2>Community, Economy and Leveling</h2>{additional_commands}</div>
        <button type="submit">💾 Save Command Settings</button>
    </form>

</div>
</div>
</body>
</html>
"#,
        guild_id,
        checked(settings.ban),
        checked(settings.kick),
        checked(settings.unban),
        checked(settings.warn),
        checked(settings.warnings),
        checked(settings.help),
        checked(settings.ping),
        checked(settings.serverinfo),
        checked(settings.userinfo),
        checked(settings.botinfo),
        checked(settings.settings),
        checked(settings.verify),
        checked(settings.security),
        checked(settings.join),
        checked(settings.leave),
        checked(settings.play),
        checked(settings.skip),
        checked(settings.pause),
        checked(settings.resume),
        checked(settings.stop),
        checked(settings.queue),
        checked(settings.nowplaying),
        checked(settings.volume),
        checked(settings.playlist),
        checked(settings.balance),
        checked(settings.pay),
        checked(settings.daily),
        checked(settings.work),
        checked(settings.deposit),
        checked(settings.withdraw),
        checked(settings.leaderboard),
        checked(settings.economy),
        checked(settings.gamble),
        checked(settings.give),
        checked(settings.steal),
        checked(settings.rank),
        checked(settings.level),
        checked(settings.xpleaderboard),
        additional_commands = additional_commands,
    );

    Html(crate::dashboard::theme::legacy(&html, &guild_id, "Commands")).into_response()
}

pub async fn save(
    State(state): State<DashboardState>,
    Path(guild_id): Path<String>,
    headers: HeaderMap,
    axum::Form(form): axum::Form<CommandsForm>,
) -> Response {
    let session = match get_session(&headers, &state) {
        Some(session) => session,
        None => return Redirect::to("/login").into_response(),
    };

    if get_user_guild(&session, &guild_id).is_none() {
        return Html("<h1>❌ You don't have permission to manage this server.</h1>")
            .into_response();
    }

    if !bot_is_in_guild(&state, &guild_id).await {
        return Html("<h1>❌ NovaBot is not installed.</h1>").into_response();
    }

    let id = match guild_id.parse::<u64>() {
        Ok(id) => id,
        Err(_) => {
            return Html("<h1>❌ Invalid server ID.</h1>").into_response();
        }
    };

    let settings = CommandSettings {
        weekly: form.weekly.is_some(),
        monthly: form.monthly.is_some(),
        jobs: form.jobs.is_some(),
        job: form.job.is_some(),
        fish: form.fish.is_some(),
        mine: form.mine.is_some(),
        hunt: form.hunt.is_some(),
        shop: form.shop.is_some(),
        buy: form.buy.is_some(),
        sell: form.sell.is_some(),
        inventory: form.inventory.is_some(),
        profile: form.profile.is_some(),
        crime: form.crime.is_some(),
        coinflip: form.coinflip.is_some(),
        slots: form.slots.is_some(),
        quests: form.quests.is_some(),
        cooldowns: form.cooldowns.is_some(),
        levelroles: form.levelroles.is_some(),
        ticket: form.ticket.is_some(),
        reactionrole: form.reactionrole.is_some(),
        giveaway: form.giveaway.is_some(),
        poll: form.poll.is_some(),
        timeout: form.timeout.is_some(),
        untimeout: form.untimeout.is_some(),
        lock: form.lock.is_some(),
        unlock: form.unlock.is_some(),
        clear: form.clear.is_some(),
        slowmode: form.slowmode.is_some(),
        ban: form.ban.is_some(),
        kick: form.kick.is_some(),
        unban: form.unban.is_some(),
        warn: form.warn.is_some(),
        warnings: form.warnings.is_some(),

        help: form.help.is_some(),
        ping: form.ping.is_some(),
        serverinfo: form.serverinfo.is_some(),
        userinfo: form.userinfo.is_some(),
        botinfo: form.botinfo.is_some(),
        settings: form.settings.is_some(),

        verify: form.verify.is_some(),

        join: form.join.is_some(),
        leave: form.leave.is_some(),
        play: form.play.is_some(),
        skip: form.skip.is_some(),
        pause: form.pause.is_some(),
        resume: form.resume.is_some(),
        stop: form.stop.is_some(),
        queue: form.queue.is_some(),
        nowplaying: form.nowplaying.is_some(),
        volume: form.volume.is_some(),
        playlist: form.playlist.is_some(),

        balance: form.balance.is_some(),
        pay: form.pay.is_some(),
        daily: form.daily.is_some(),
        work: form.work.is_some(),
        deposit: form.deposit.is_some(),
        withdraw: form.withdraw.is_some(),
        leaderboard: form.leaderboard.is_some(),
        economy: form.economy.is_some(),
        gamble: form.gamble.is_some(),
        give: form.give.is_some(),
        steal: form.steal.is_some(),

        security: form.security.is_some(),

        rank: form.rank.is_some(),
        level: form.level.is_some(),
        xpleaderboard: form.xpleaderboard.is_some(),
    };

    if let Err(error) = storage::save_json(id, "commands.json", &settings) {
        eprintln!("Failed to save command settings: {:?}", error);

        return Html("<h1>❌ Failed to save command settings.</h1>").into_response();
    }

    Redirect::to(&format!("/server/{}/commands", guild_id)).into_response()
}
