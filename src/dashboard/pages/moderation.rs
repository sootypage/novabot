use axum::{
    extract::{Path, State},
    http::HeaderMap,
    response::{Html, IntoResponse, Redirect, Response},
};

use serde::Deserialize;

use crate::{
    commands::server::settings::ServerSettings,
    dashboard::{
        helpers::{
            bot_is_in_guild,
            get_session,
            get_user_guild,
            html_escape,
        },
        state::DashboardState,
    },
    storage,
};

#[derive(Debug, Deserialize)]
pub struct ModerationForm {
    pub warnings_enabled: Option<String>,
    pub logging_enabled: Option<String>,
    pub logging_channel: String,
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
            "<h1>❌ NovaBot is not installed on this server.</h1>"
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

    let settings: ServerSettings =
        match storage::load_json(
            id,
            "settings.json",
        ) {
            Ok(Some(settings)) => settings,

            _ => ServerSettings::default(),
        };

    let logging_channel = settings
        .logging_channel
        .map(|id| id.to_string())
        .unwrap_or_default();

    let checked_warnings =
        if settings.warnings_enabled {
            "checked"
        } else {
            ""
        };

    let checked_logging =
        if settings.logging_enabled {
            "checked"
        } else {
            ""
        };

    let html = format!(
        r#"
<!DOCTYPE html>
<html>
<head>
<meta charset="UTF-8">
<meta name="viewport" content="width=device-width, initial-scale=1.0">

<title>Moderation - NovaBot</title>

<style>
body {{
    margin: 0;
    background: #0f172a;
    color: white;
    font-family: Arial, sans-serif;
}}

.container {{
    max-width: 850px;
    margin: 40px auto;
    padding: 20px;
}}

.card {{
    background: #1e293b;
    border: 1px solid #334155;
    border-radius: 16px;
    padding: 28px;
}}

h1 {{
    margin-top: 0;
}}

p {{
    color: #94a3b8;
}}

.section {{
    margin-top: 25px;
    padding: 20px;
    background: #111827;
    border-radius: 12px;
}}

label {{
    display: block;
    margin: 12px 0;
}}

input[type="text"] {{
    width: 100%;
    box-sizing: border-box;
    padding: 11px;
    background: #0f172a;
    color: white;
    border: 1px solid #475569;
    border-radius: 8px;
}}

button {{
    margin-top: 20px;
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

<h1>🛡️ Moderation</h1>

<p>
Configure moderation warnings and moderation logging.
</p>

<form method="post">

<div class="section">

<h2>Warnings</h2>

<label>
<input type="checkbox" name="warnings_enabled" {}>

Enable warnings
</label>

<p>
Controls the warning system and warning storage.
</p>

</div>

<div class="section">

<h2>Moderation Logs</h2>

<label>
<input type="checkbox" name="logging_enabled" {}>

Enable moderation logs
</label>

<p>
Moderation actions such as bans, kicks and warnings
will be logged when this is enabled.
</p>

<label>
Moderation log channel

<input
type="text"
name="logging_channel"
value="{}"
placeholder="Discord channel ID"
/>

</label>

</div>

<button type="submit">
💾 Save Moderation Settings
</button>

</form>

</div>

</div>

</body>
</html>
"#,
        guild_id,
        checked_warnings,
        checked_logging,
        html_escape(&logging_channel),
    );

    Html(html).into_response()
}

pub async fn save(
    State(state): State<DashboardState>,
    Path(guild_id): Path<String>,
    headers: HeaderMap,
    axum::Form(form): axum::Form<ModerationForm>,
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

    let mut settings: ServerSettings =
        match storage::load_json(
            id,
            "settings.json",
        ) {
            Ok(Some(settings)) => settings,
            _ => ServerSettings::default(),
        };

    settings.warnings_enabled =
        form.warnings_enabled.is_some();

    settings.logging_enabled =
        form.logging_enabled.is_some();

    settings.logging_channel =
        form.logging_channel
            .trim()
            .parse::<u64>()
            .ok();

    if let Err(error) =
        storage::save_json(
            id,
            "settings.json",
            &settings,
        )
    {
        eprintln!(
            "Failed to save moderation settings: {:?}",
            error
        );

        return Html(
            "<h1>❌ Failed to save moderation settings.</h1>"
        )
        .into_response();
    }

    Redirect::to(
        &format!(
            "/server/{}/moderation",
            guild_id
        )
    )
    .into_response()
}