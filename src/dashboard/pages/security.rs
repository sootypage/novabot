use axum::{
    extract::{Form, Path, State},
    http::HeaderMap,
    response::{Html, IntoResponse, Redirect, Response},
};

use serde::Deserialize;

use crate::{
    dashboard::{
        helpers::{
            bot_is_in_guild,
            get_session,
            get_user_guild,
            html_escape,
        },
        state::DashboardState,
    },
    security::settings::SecuritySettings,
    storage,
};

#[derive(Debug, Deserialize)]
pub struct SecurityForm {
    pub log_channel_id: Option<String>,
    pub anti_raid_enabled: Option<String>,
    pub anti_spam_enabled: Option<String>,
    pub anti_nuke_enabled: Option<String>,
    pub scam_image_detection_enabled: Option<String>,
    pub blocked_link: Option<String>,
    pub blocked_word: Option<String>,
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

    let settings: SecuritySettings =
        match storage::load_json(
            guild_id.parse::<u64>().unwrap_or_default(),
            "security.json",
        ) {
            Ok(Some(settings)) => settings,

            Ok(None) => SecuritySettings::default(),

            Err(error) => {
                eprintln!(
                    "Failed to load security settings for {}: {:?}",
                    guild_id,
                    error
                );

                SecuritySettings::default()
            }
        };

    let guild_name = html_escape(&guild.name);

    let blocked_links_html: String = settings
        .blocked_links
        .iter()
        .map(|link| {
            format!(
                r#"<div class="block-item">
                    <strong>{}</strong>
                    <button type="button" onclick="removeBlockedLink('{}')" class="remove-btn">Remove</button>
                </div>"#,
                html_escape(link),
                html_escape(link)
            )
        })
        .collect::<Vec<_>>()
        .join("\n");

    let blocked_words_html: String = settings
        .blocked_words
        .iter()
        .map(|word| {
            format!(
                r#"<div class="block-item">
                    <strong>{}</strong>
                    <button type="button" onclick="removeBlockedWord('{}')" class="remove-btn">Remove</button>
                </div>"#,
                html_escape(word),
                html_escape(word)
            )
        })
        .collect::<Vec<_>>()
        .join("\n");

    let html = format!(
        r#"<!DOCTYPE html>
<html>

<head>

<meta charset="UTF-8">

<meta
    name="viewport"
    content="width=device-width, initial-scale=1.0"
>

<title>Security - {}</title>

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
    max-width: 900px;
    margin: 40px auto;
    padding: 0 20px;
}}

.card {{
    background: #1e293b;
    border: 1px solid #334155;
    border-radius: 16px;
    padding: 30px;
    margin-bottom: 30px;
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

input[type="checkbox"] {{
    width: auto;
    margin-right: 10px;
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

.remove-btn {{
    background: #dc2626;
    padding: 6px 12px;
    font-size: 14px;
}}

.remove-btn:hover {{
    background: #b91c1c;
}}

.back {{
    display: inline-block;
    margin-bottom: 20px;

    color: #93c5fd;
    text-decoration: none;
}}

.block-item {{
    background: #0f172a;
    padding: 15px;
    border-radius: 8px;
    margin-bottom: 10px;
    display: flex;
    justify-content: space-between;
    align-items: center;
}}

h2 {{
    margin-top: 0;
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
    Security Settings
</h2>

<p>
    Configure security features for
    <strong>{}</strong>.
</p>

<form
    method="post"
    action="/server/{}/security"
>

<label for="log_channel_id">
    Security Log Channel ID
</label>

<input
    type="text"
    id="log_channel_id"
    name="log_channel_id"
    value="{}"
    placeholder="e.g., 123456789012345678"
>

<label>
    <input type="checkbox" name="anti_raid_enabled" value="true" {}>
    Enable Anti-Raid
</label>

<label>
    <input type="checkbox" name="anti_spam_enabled" value="true" {}>
    Enable Anti-Spam
</label>

<label>
    <input type="checkbox" name="anti_nuke_enabled" value="true" {}>
    Enable Anti-Nuke
</label>

<label>
    <input type="checkbox" name="scam_image_detection_enabled" value="true" {}>
    Enable Scam Image Detection
</label>

<button type="submit">
    💾 Save Settings
</button>

</form>

</div>

<div class="card">

<h2>
    Blocked Links
</h2>

<p>
    Add URLs that should be automatically deleted.
</p>

<div id="blocked-links">
    {}
</div>

<form
    method="post"
    action="/server/{}/security/blocklink"
>

<input
    type="text"
    name="blocked_link"
    placeholder="e.g., scam-site.com"
    required
>

<button type="submit">
    ➕ Block Link
</button>

</form>

</div>

<div class="card">

<h2>
    Blocked Words
</h2>

<p>
    Add words that should be automatically deleted.
</p>

<div id="blocked-words">
    {}
</div>

<form
    method="post"
    action="/server/{}/security/blockword"
>

<input
    type="text"
    name="blocked_word"
    placeholder="e.g., badword"
    required
>

<button type="submit">
    ➕ Block Word
</button>

</form>

</div>

</div>

<script>
function removeBlockedLink(link) {{
    if (confirm('Unblock this link?')) {{
        window.location.href = '/server/{}/security/unblocklink/' + encodeURIComponent(link);
    }}
}}

function removeBlockedWord(word) {{
    if (confirm('Unblock this word?')) {{
        window.location.href = '/server/{}/security/unblockword/' + encodeURIComponent(word);
    }}
}}
</script>

</body>

</html>"#,
        guild_name,
        html_escape(&guild.id),
        guild_name,
        html_escape(&guild.id),
        settings.log_channel_id.map_or(String::new(), |id| id.to_string()),
        if settings.anti_raid_enabled { "checked" } else { "" },
        if settings.anti_spam_enabled { "checked" } else { "" },
        if settings.anti_nuke_enabled { "checked" } else { "" },
        if settings.scam_image_detection_enabled { "checked" } else { "" },
        html_escape(&guild.id),
        blocked_links_html,
        html_escape(&guild.id),
        blocked_words_html,
        html_escape(&guild.id),
        html_escape(&guild.id),
    );

    Html(html).into_response()
}

pub async fn save(
    State(state): State<DashboardState>,
    headers: HeaderMap,
    Path(guild_id): Path<String>,
    Form(form): Form<SecurityForm>,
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

    let mut settings: SecuritySettings =
        match storage::load_json(
            guild_id_number,
            "security.json",
        ) {
            Ok(Some(settings)) => settings,

            Ok(None) => SecuritySettings::default(),

            Err(error) => {
                eprintln!(
                    "Failed to load security settings: {:?}",
                    error
                );

                SecuritySettings::default()
            }
        };

    if let Some(channel_id) = form.log_channel_id {
        if let Ok(id) = channel_id.parse::<u64>() {
            settings.log_channel_id = Some(id);
        }
    }

    settings.anti_raid_enabled = form.anti_raid_enabled.is_some();
    settings.anti_spam_enabled = form.anti_spam_enabled.is_some();
    settings.anti_nuke_enabled = form.anti_nuke_enabled.is_some();
    settings.scam_image_detection_enabled = form.scam_image_detection_enabled.is_some();

    if let Err(error) = storage::save_json(
        guild_id_number,
        "security.json",
        &settings,
    ) {
        eprintln!(
            "Failed to save security settings: {:?}",
            error
        );

        return Html(
            "❌ Failed to save security settings.",
        )
        .into_response();
    }

    Redirect::to(
        &format!(
            "/server/{}/security",
            guild_id
        )
    )
    .into_response()
}

pub async fn block_link(
    State(state): State<DashboardState>,
    headers: HeaderMap,
    Path(guild_id): Path<String>,
    Form(form): Form<SecurityForm>,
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

    let guild_id_number = match guild_id.parse::<u64>() {
        Ok(id) => id,
        Err(_) => {
            return Html("❌ Invalid server ID.").into_response();
        }
    };

    let mut settings: SecuritySettings =
        match storage::load_json(guild_id_number, "security.json") {
            Ok(Some(settings)) => settings,
            Ok(None) => SecuritySettings::default(),
            Err(error) => {
                eprintln!("Failed to load security settings: {:?}", error);
                SecuritySettings::default()
            }
        };

    if let Some(link) = form.blocked_link {
        settings.blocked_links.insert(link.to_lowercase());
    }

    if let Err(error) = storage::save_json(guild_id_number, "security.json", &settings) {
        eprintln!("Failed to save security settings: {:?}", error);
        return Html("❌ Failed to block link.").into_response();
    }

    Redirect::to(&format!("/server/{}/security", guild_id)).into_response()
}

pub async fn unblock_link(
    State(state): State<DashboardState>,
    headers: HeaderMap,
    Path((guild_id, link)): Path<(String, String)>,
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

    let guild_id_number = match guild_id.parse::<u64>() {
        Ok(id) => id,
        Err(_) => {
            return Html("❌ Invalid server ID.").into_response();
        }
    };

    let mut settings: SecuritySettings =
        match storage::load_json(guild_id_number, "security.json") {
            Ok(Some(settings)) => settings,
            Ok(None) => SecuritySettings::default(),
            Err(error) => {
                eprintln!("Failed to load security settings: {:?}", error);
                SecuritySettings::default()
            }
        };

    let decoded_link = urlencoding::decode(&link.clone()).unwrap_or(link.into()).to_string();
    settings.blocked_links.remove(&decoded_link.to_lowercase());

    if let Err(error) = storage::save_json(guild_id_number, "security.json", &settings) {
        eprintln!("Failed to save security settings: {:?}", error);
        return Html("❌ Failed to unblock link.").into_response();
    }

    Redirect::to(&format!("/server/{}/security", guild_id)).into_response()
}

pub async fn block_word(
    State(state): State<DashboardState>,
    headers: HeaderMap,
    Path(guild_id): Path<String>,
    Form(form): Form<SecurityForm>,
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

    let guild_id_number = match guild_id.parse::<u64>() {
        Ok(id) => id,
        Err(_) => {
            return Html("❌ Invalid server ID.").into_response();
        }
    };

    let mut settings: SecuritySettings =
        match storage::load_json(guild_id_number, "security.json") {
            Ok(Some(settings)) => settings,
            Ok(None) => SecuritySettings::default(),
            Err(error) => {
                eprintln!("Failed to load security settings: {:?}", error);
                SecuritySettings::default()
            }
        };

    if let Some(word) = form.blocked_word {
        settings.blocked_words.insert(word.to_lowercase());
    }

    if let Err(error) = storage::save_json(guild_id_number, "security.json", &settings) {
        eprintln!("Failed to save security settings: {:?}", error);
        return Html("❌ Failed to block word.").into_response();
    }

    Redirect::to(&format!("/server/{}/security", guild_id)).into_response()
}

pub async fn unblock_word(
    State(state): State<DashboardState>,
    headers: HeaderMap,
    Path((guild_id, word)): Path<(String, String)>,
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

    let guild_id_number = match guild_id.parse::<u64>() {
        Ok(id) => id,
        Err(_) => {
            return Html("❌ Invalid server ID.").into_response();
        }
    };

    let mut settings: SecuritySettings =
        match storage::load_json(guild_id_number, "security.json") {
            Ok(Some(settings)) => settings,
            Ok(None) => SecuritySettings::default(),
            Err(error) => {
                eprintln!("Failed to load security settings: {:?}", error);
                SecuritySettings::default()
            }
        };

    let decoded_word = urlencoding::decode(&word.clone()).unwrap_or(word.into()).to_string();
    settings.blocked_words.remove(&decoded_word.to_lowercase());

    if let Err(error) = storage::save_json(guild_id_number, "security.json", &settings) {
        eprintln!("Failed to save security settings: {:?}", error);
        return Html("❌ Failed to unblock word.").into_response();
    }

    Redirect::to(&format!("/server/{}/security", guild_id)).into_response()
}
