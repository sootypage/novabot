use axum::{
    extract::{Form, Path, State},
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
pub struct SettingsForm {
    pub prefix: String,
}

pub async fn page(
    State(state): State<DashboardState>,
    headers: HeaderMap,
    Path(guild_id): Path<String>,
) -> Response {
    let session = match get_session(&headers, &state) {
        Some(session) => session,
        None => {
            return Redirect::to("/login").into_response();
        }
    };

    let guild = match get_user_guild(&session, &guild_id) {
        Some(guild) => guild,
        None => {
            return Html(
                r#"<!DOCTYPE html>
<html>
<head>
    <meta charset="UTF-8">
    <meta name="viewport" content="width=device-width, initial-scale=1.0">
    <title>Access Denied - Nova Dashboard</title>
    <style>
        body {
            font-family: Arial, sans-serif;
            background: #111827;
            color: white;
            text-align: center;
            padding: 80px 20px;
        }

        .box {
            max-width: 600px;
            margin: auto;
            background: #1f2937;
            padding: 40px;
            border-radius: 16px;
        }

        a {
            color: #60a5fa;
            text-decoration: none;
        }
    </style>
</head>
<body>
    <div class="box">
        <h1>🚫 Access Denied</h1>

        <p>
            You do not own or have Administrator permission
            in this server.
        </p>

        <p>
            <a href="/dashboard">
                ← Back to Dashboard
            </a>
        </p>
    </div>
</body>
</html>"#
                    .to_string(),
            )
            .into_response();
        }
    };

    if !bot_is_in_guild(&state, &guild_id).await {
        return Html(
            format!(
                r#"<!DOCTYPE html>
<html>
<head>
    <meta charset="UTF-8">
    <meta name="viewport" content="width=device-width, initial-scale=1.0">

    <title>{} - Nova Dashboard</title>

    <style>
        body {{
            font-family: Arial, sans-serif;
            background: #111827;
            color: white;
            text-align: center;
            padding: 80px 20px;
        }}

        .box {{
            max-width: 650px;
            margin: auto;
            background: #1f2937;
            padding: 40px;
            border-radius: 16px;
        }}

        .warning {{
            background: #3f2a12;
            border: 1px solid #f59e0b;
            padding: 20px;
            border-radius: 12px;
            margin: 25px 0;
        }}

        a {{
            color: #60a5fa;
            text-decoration: none;
        }}
    </style>
</head>

<body>

<div class="box">

    <h1>🤖 {}</h1>

    <div class="warning">
        <h2>NovaBot is not installed</h2>

        <p>
            NovaBot needs to be in this Discord server
            before you can configure it.
        </p>
    </div>

    <p>
        <a href="/dashboard">
            ← Back to Dashboard
        </a>
    </p>

</div>

</body>
</html>"#,
                html_escape(&guild.name),
                html_escape(&guild.name),
            ),
        )
        .into_response();
    }

    let settings: ServerSettings =
        match storage::load_json(
            guild_id.parse::<u64>().unwrap_or_default(),
            "settings.json",
        ) {
            Ok(Some(settings)) => settings,

            Ok(None) => ServerSettings::default(),

            Err(error) => {
                eprintln!(
                    "Failed to load settings for {}: {:?}",
                    guild_id,
                    error
                );

                ServerSettings::default()
            }
        };

    let guild_name = html_escape(&guild.name);

    let html = format!(
        r#"<!DOCTYPE html>
<html>

<head>

<meta charset="UTF-8">

<meta
    name="viewport"
    content="width=device-width, initial-scale=1.0"
>

<title>Server Settings - {}</title>

<style>

* {{
    box-sizing: border-box;
}}

body {{
    margin: 0;
    font-family: Arial, sans-serif;
    background: #0f172a;
    color: white;
}}

.header {{
    background: #111827;
    border-bottom: 1px solid #374151;
    padding: 20px 30px;

    display: flex;
    justify-content: space-between;
    align-items: center;
}}

.header h1 {{
    margin: 0;
}}

.header a {{
    color: #93c5fd;
    text-decoration: none;
}}

.container {{
    max-width: 800px;
    margin: 40px auto;
    padding: 0 20px;
}}

.card {{
    background: #1e293b;
    border: 1px solid #334155;
    border-radius: 16px;
    padding: 30px;
}}

label {{
    display: block;
    margin-bottom: 8px;
    font-weight: bold;
}}

input {{
    width: 100%;
    padding: 12px;

    background: #0f172a;
    color: white;

    border: 1px solid #475569;
    border-radius: 8px;

    margin-bottom: 20px;
}}

button {{
    background: #2563eb;
    color: white;

    border: none;
    border-radius: 8px;

    padding: 12px 20px;

    font-weight: bold;
    cursor: pointer;
}}

button:hover {{
    background: #1d4ed8;
}}

.back {{
    display: inline-block;
    margin-bottom: 20px;

    color: #93c5fd;
    text-decoration: none;
}}

.info {{
    background: #172554;
    border: 1px solid #1e40af;

    padding: 15px;
    border-radius: 10px;

    margin-bottom: 25px;
}}

</style>

</head>

<body>

<div class="header">

<h1>
    ⚙️ Nova Dashboard
</h1>

<a href="/logout">
    Logout
</a>

</div>

<div class="container">

<a
    class="back"
    href="/server/{}"
>
    ← Back to Server
</a>

<div class="card">

<h2>
    Server Settings
</h2>

<p>
    Configure general settings for
    <strong>{}</strong>.
</p>

<div class="info">

<strong>Current settings</strong>

<p>
    Welcome System:
    <strong>{}</strong>
</p>

<p>
    Moderation Logging:
    <strong>{}</strong>
</p>

<p>
    Verification:
    <strong>{}</strong>
</p>

</div>

<form
    method="post"
    action="/server/{}/settings"
>

<label for="prefix">
    Command Prefix
</label>

<input
    type="text"
    id="prefix"
    name="prefix"
    value="{}"
    maxlength="10"
    required
>

<button type="submit">
    💾 Save Settings
</button>

</form>

</div>

</div>

</body>

</html>"#,
        guild_name,
        html_escape(&guild.id),
        guild_name,

        if settings.welcome_enabled {
            "Enabled"
        } else {
            "Disabled"
        },

        if settings.logging_enabled {
            "Enabled"
        } else {
            "Disabled"
        },

        if settings.verification_enabled {
            "Enabled"
        } else {
            "Disabled"
        },

        html_escape(&guild.id),
        html_escape(&settings.prefix),
    );

    Html(html).into_response()
}

pub async fn save(
    State(state): State<DashboardState>,
    headers: HeaderMap,
    Path(guild_id): Path<String>,
    Form(form): Form<SettingsForm>,
) -> Response {
    let session = match get_session(&headers, &state) {
        Some(session) => session,
        None => {
            return Redirect::to("/login").into_response();
        }
    };

    if get_user_guild(&session, &guild_id).is_none() {
        return Html(
            "❌ You do not have permission to manage this server.",
        )
        .into_response();
    }

    if !bot_is_in_guild(&state, &guild_id).await {
        return Html(
            "❌ NovaBot is not installed in this server.",
        )
        .into_response();
    }

    let guild_id_number = match guild_id.parse::<u64>() {
        Ok(id) => id,

        Err(_) => {
            return Html(
                "❌ Invalid server ID.",
            )
            .into_response();
        }
    };

    let mut settings: ServerSettings =
        match storage::load_json(
            guild_id_number,
            "settings.json",
        ) {
            Ok(Some(settings)) => settings,

            Ok(None) => ServerSettings::default(),

            Err(error) => {
                eprintln!(
                    "Failed to load settings: {:?}",
                    error
                );

                ServerSettings::default()
            }
        };

    let prefix = form.prefix.trim();

    if prefix.is_empty() {
        return Html(
            "❌ Prefix cannot be empty.",
        )
        .into_response();
    }

    if prefix.len() > 10 {
        return Html(
            "❌ Prefix cannot be longer than 10 characters.",
        )
        .into_response();
    }

    settings.prefix = prefix.to_string();

    if let Err(error) = storage::save_json(
        guild_id_number,
        "settings.json",
        &settings,
    ) {
        eprintln!(
            "Failed to save settings: {:?}",
            error
        );

        return Html(
            "❌ Failed to save settings.",
        )
        .into_response();
    }

    Redirect::to(
        &format!(
            "/server/{}/settings",
            guild_id
        )
    )
    .into_response()
}