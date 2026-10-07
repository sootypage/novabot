use axum::{
    extract::{Path, State},
    http::HeaderMap,
    response::{Html, IntoResponse, Redirect, Response},
};

use serde::Deserialize;

use crate::{
    commands::server::commands::CommandSettings,
    dashboard::{
        helpers::{
            bot_is_in_guild,
            get_session,
            get_user_guild,
        },
        state::DashboardState,
    },
    storage,
};

#[derive(Debug, Deserialize)]
pub struct CommandsForm {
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
}

pub async fn page(
    State(state): State<DashboardState>,
    Path(guild_id): Path<String>,
    headers: HeaderMap,
) -> Response {
    let session = match get_session(&headers, &state) {
        Some(session) => session,
        None => {
            return Redirect::to("/login")
                .into_response();
        }
    };

    if get_user_guild(&session, &guild_id).is_none() {
        return Html(
            "<h1>❌ You don't have permission to manage this server.</h1>"
        )
        .into_response();
    }

    if !bot_is_in_guild(
        &state,
        &guild_id,
    )
    .await
    {
        return Html(
            "<h1>❌ NovaBot is not installed.</h1>"
        )
        .into_response();
    }

    let id = match guild_id.parse::<u64>() {
        Ok(id) => id,
        Err(_) => {
            return Html(
                "<h1>❌ Invalid server ID.</h1>"
            )
            .into_response();
        }
    };

    let settings: CommandSettings =
        match storage::load_json(
            id,
            "commands.json",
        ) {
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

    let html = format!(
        r#"
<!DOCTYPE html>
<html>
<head>

<meta charset="UTF-8">
<meta name="viewport" content="width=device-width, initial-scale=1.0">

<title>Commands - NovaBot</title>

<style>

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
}}

button {{
    margin-top: 25px;
    padding: 12px 20px;
    background: #2563eb;
    color: white;
    border: 0;
    border-radius: 8px;
    cursor: pointer;
}}

a {{
    color: #93c5fd;
    text-decoration: none;
}}

</style>

</head>

<body>

<div class="container">

<div class="card">

<a href="/server/{}">← Back to Server</a>

<h1>⚡ Commands</h1>

<p>
Enable or disable commands for this server.
</p>

<form method="post">

<div class="category">

<h2>🛡️ Moderation</h2>

<div class="command">
<label>
<span>!ban</span>
<input type="checkbox" name="ban" {}>
</label>
</div>

<div class="command">
<label>
<span>!kick</span>
<input type="checkbox" name="kick" {}>
</label>
</div>

<div class="command">
<label>
<span>!unban</span>
<input type="checkbox" name="unban" {}>
</label>
</div>

<div class="command">
<label>
<span>!warn</span>
<input type="checkbox" name="warn" {}>
</label>
</div>

<div class="command">
<label>
<span>!warnings</span>
<input type="checkbox" name="warnings" {}>
</label>
</div>

</div>

<div class="category">

<h2>ℹ️ Server</h2>

<div class="command">
<label>
<span>!help</span>
<input type="checkbox" name="help" {}>
</label>
</div>

<div class="command">
<label>
<span>!ping</span>
<input type="checkbox" name="ping" {}>
</label>
</div>

<div class="command">
<label>
<span>!serverinfo</span>
<input type="checkbox" name="serverinfo" {}>
</label>
</div>

<div class="command">
<label>
<span>!userinfo</span>
<input type="checkbox" name="userinfo" {}>
</label>
</div>

<div class="command">
<label>
<span>!botinfo</span>
<input type="checkbox" name="botinfo" {}>
</label>
</div>

<div class="command">
<label>
<span>!settings</span>
<input type="checkbox" name="settings" {}>
</label>
</div>

</div>

<div class="category">

<h2>🛡️ Verification</h2>

<div class="command">
<label>
<span>!verify</span>
<input type="checkbox" name="verify" {}>
</label>
</div>

</div>

<div class="category">

<h2>🎵 Music</h2>

<div class="command">
<label>
<span>!join</span>
<input type="checkbox" name="join" {}>
</label>
</div>

<div class="command">
<label>
<span>!leave</span>
<input type="checkbox" name="leave" {}>
</label>
</div>

<div class="command">
<label>
<span>!play</span>
<input type="checkbox" name="play" {}>
</label>
</div>

<div class="command">
<label>
<span>!skip</span>
<input type="checkbox" name="skip" {}>
</label>
</div>

<div class="command">
<label>
<span>!pause</span>
<input type="checkbox" name="pause" {}>
</label>
</div>

<div class="command">
<label>
<span>!resume</span>
<input type="checkbox" name="resume" {}>
</label>
</div>

<div class="command">
<label>
<span>!stop</span>
<input type="checkbox" name="stop" {}>
</label>
</div>

<div class="command">
<label>
<span>!queue</span>
<input type="checkbox" name="queue" {}>
</label>
</div>

<div class="command">
<label>
<span>!nowplaying</span>
<input type="checkbox" name="nowplaying" {}>
</label>
</div>

<div class="command">
<label>
<span>!volume</span>
<input type="checkbox" name="volume" {}>
</label>
</div>

<div class="command">
<label>
<span>!playlist</span>
<input type="checkbox" name="playlist" {}>
</label>
</div>

</div>

<button type="submit">
💾 Save Command Settings
</button>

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
    );

    Html(html).into_response()
}

pub async fn save(
    State(state): State<DashboardState>,
    Path(guild_id): Path<String>,
    headers: HeaderMap,
    axum::Form(form): axum::Form<CommandsForm>,
) -> Response {
    let session = match get_session(&headers, &state) {
        Some(session) => session,
        None => {
            return Redirect::to("/login")
                .into_response();
        }
    };

    if get_user_guild(
        &session,
        &guild_id,
    )
    .is_none()
    {
        return Html(
            "<h1>❌ You don't have permission to manage this server.</h1>"
        )
        .into_response();
    }

    if !bot_is_in_guild(
        &state,
        &guild_id,
    )
    .await
    {
        return Html(
            "<h1>❌ NovaBot is not installed.</h1>"
        )
        .into_response();
    }

    let id = match guild_id.parse::<u64>() {
        Ok(id) => id,
        Err(_) => {
            return Html(
                "<h1>❌ Invalid server ID.</h1>"
            )
            .into_response();
        }
    };

    let settings = CommandSettings {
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
    };

    if let Err(error) =
        storage::save_json(
            id,
            "commands.json",
            &settings,
        )
    {
        eprintln!(
            "Failed to save command settings: {:?}",
            error
        );

        return Html(
            "<h1>❌ Failed to save command settings.</h1>"
        )
        .into_response();
    }

    Redirect::to(
        &format!(
            "/server/{}/commands",
            guild_id
        )
    )
    .into_response()
}