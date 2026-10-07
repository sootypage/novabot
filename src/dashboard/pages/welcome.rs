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
pub struct WelcomeForm {
    pub welcome_enabled: Option<String>,
    pub welcome_channel: String,
    pub welcome_message: String,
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

    let settings: ServerSettings =
        match storage::load_json(
            id,
            "settings.json",
        ) {
            Ok(Some(settings)) => settings,
            _ => ServerSettings::default(),
        };

    let channel = settings
        .welcome_channel
        .map(|id| id.to_string())
        .unwrap_or_default();

    let checked =
        if settings.welcome_enabled {
            "checked"
        } else {
            ""
        };

    let message =
        html_escape(&settings.welcome_message);

    let html = format!(
        r#"
<!DOCTYPE html>
<html>
<head>
<meta charset="UTF-8">
<meta name="viewport" content="width=device-width, initial-scale=1.0">

<title>Welcome - NovaBot</title>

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

.section {{
    margin-top: 25px;
    padding: 20px;
    background: #111827;
    border-radius: 12px;
}}

input,
textarea {{
    width: 100%;
    box-sizing: border-box;
    padding: 11px;
    background: #0f172a;
    color: white;
    border: 1px solid #475569;
    border-radius: 8px;
}}

textarea {{
    min-height: 130px;
    resize: vertical;
}}

label {{
    display: block;
    margin: 15px 0;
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

.help {{
    color: #94a3b8;
    font-size: 14px;
}}
</style>
</head>

<body>

<div class="container">

<div class="card">

<a href="/server/{}">← Back to Server</a>

<h1>👋 Welcome System</h1>

<p>
Configure welcome messages and the channel new members
should be welcomed in.
</p>

<form method="post">

<div class="section">

<label>
<input
type="checkbox"
name="welcome_enabled"
{}
>
Enable welcome messages
</label>

<label>
Welcome channel

<input
type="text"
name="welcome_channel"
value="{}"
placeholder="Discord channel ID"
/>

</label>

</div>

<div class="section">

<h2>Welcome Message</h2>

<textarea
name="welcome_message"
>{}</textarea>

<p class="help">
Available variables:
<br>
{{user}} — mentions the new member
<br>
{{username}} — member username
<br>
{{server}} — server name
<br>
{{member_count}} — current member count
</p>

</div>

<button type="submit">
💾 Save Welcome Settings
</button>

</form>

</div>

</div>

</body>
</html>
"#,
        guild_id,
        checked,
        html_escape(&channel),
        message,
    );

    Html(html).into_response()
}

pub async fn save(
    State(state): State<DashboardState>,
    Path(guild_id): Path<String>,
    headers: HeaderMap,
    axum::Form(form): axum::Form<WelcomeForm>,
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

    settings.welcome_enabled =
        form.welcome_enabled.is_some();

    settings.welcome_channel =
        form.welcome_channel
            .trim()
            .parse::<u64>()
            .ok();

    if !form.welcome_message.trim().is_empty() {
        settings.welcome_message =
            form.welcome_message;
    }

    if let Err(error) =
        storage::save_json(
            id,
            "settings.json",
            &settings,
        )
    {
        eprintln!(
            "Failed to save welcome settings: {:?}",
            error
        );

        return Html(
            "<h1>❌ Failed to save welcome settings.</h1>"
        )
        .into_response();
    }

    Redirect::to(
        &format!(
            "/server/{}/welcome",
            guild_id
        )
    )
    .into_response()
}