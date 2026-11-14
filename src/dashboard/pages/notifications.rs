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
    notifications::settings::{NotificationSettings, TwitchStreamer, YouTubeCreator},
    storage,
};

#[derive(Debug, Deserialize)]
pub struct NotificationsForm {
    pub twitch_username: Option<String>,
    pub twitch_channel_id: Option<String>,
    pub twitch_enabled: Option<String>,
    pub youtube_channel_id: Option<String>,
    pub youtube_discord_channel_id: Option<String>,
    pub youtube_notify_livestreams: Option<String>,
    pub youtube_notify_uploads: Option<String>,
    pub youtube_enabled: Option<String>,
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

    let settings: NotificationSettings =
        match storage::load_json(
            guild_id.parse::<u64>().unwrap_or_default(),
            "notifications.json",
        ) {
            Ok(Some(settings)) => settings,

            Ok(None) => NotificationSettings::default(),

            Err(error) => {
                eprintln!(
                    "Failed to load notification settings for {}: {:?}",
                    guild_id,
                    error
                );

                NotificationSettings::default()
            }
        };

    let guild_name = html_escape(&guild.name);

    let twitch_streamers_html: String = settings
        .twitch_streamers
        .iter()
        .map(|(id, streamer)| {
            format!(
                r#"<div class="streamer-item">
                    <strong>{}</strong> → Channel ID: {} 
                    <button type="button" onclick="removeTwitchStreamer('{}')" class="remove-btn">Remove</button>
                </div>"#,
                html_escape(&streamer.username),
                streamer.discord_channel_id,
                html_escape(id)
            )
        })
        .collect::<Vec<_>>()
        .join("\n");

    let youtube_creators_html: String = settings
        .youtube_creators
        .iter()
        .map(|(id, creator)| {
            format!(
                r#"<div class="creator-item">
                    <strong>Channel ID: {}</strong> → Discord Channel: {} 
                    (Livestreams: {}, Uploads: {})
                    <button type="button" onclick="removeYouTubeCreator('{}')" class="remove-btn">Remove</button>
                </div>"#,
                html_escape(&creator.channel_id),
                creator.discord_channel_id,
                if creator.notify_livestreams { "✓" } else { "✗" },
                if creator.notify_uploads { "✓" } else { "✗" },
                html_escape(id)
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

<title>Notifications - {}</title>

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

.streamer-item, .creator-item {{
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
    Twitch Notifications
</h2>

<p>
    Configure Twitch streamer notifications.
</p>

<div id="twitch-streamers">
    {}
</div>

<form
    method="post"
    action="/server/{}/notifications"
>

<label for="twitch_username">
    Twitch Username
</label>

<input
    type="text"
    id="twitch_username"
    name="twitch_username"
    placeholder="e.g., ninja"
>

<label for="twitch_channel_id">
    Discord Channel ID
</label>

<input
    type="text"
    id="twitch_channel_id"
    name="twitch_channel_id"
    placeholder="e.g., 123456789012345678"
>

<label>
    <input type="checkbox" name="twitch_enabled" value="true" checked>
    Enable notifications
</label>

<button type="submit">
    ➕ Add Twitch Streamer
</button>

</form>

</div>

<div class="card">

<h2>
    YouTube Notifications
</h2>

<p>
    Configure YouTube creator notifications.
</p>

<div id="youtube-creators">
    {}
</div>

<form
    method="post"
    action="/server/{}/notifications"
>

<label for="youtube_channel_id">
    YouTube Channel ID
</label>

<input
    type="text"
    id="youtube_channel_id"
    name="youtube_channel_id"
    placeholder="e.g., UCxxxxxxxxxxxxxxxxxxxxxx"
>

<label for="youtube_discord_channel_id">
    Discord Channel ID
</label>

<input
    type="text"
    id="youtube_discord_channel_id"
    name="youtube_discord_channel_id"
    placeholder="e.g., 123456789012345678"
>

<label>
    <input type="checkbox" name="youtube_notify_livestreams" value="true" checked>
    Notify on livestreams
</label>

<label>
    <input type="checkbox" name="youtube_notify_uploads" value="true" checked>
    Notify on uploads
</label>

<label>
    <input type="checkbox" name="youtube_enabled" value="true" checked>
    Enable notifications
</label>

<button type="submit">
    ➕ Add YouTube Creator
</button>

</form>

</div>

</div>

<script>
function removeTwitchStreamer(id) {{
    if (confirm('Remove this Twitch streamer?')) {{
        window.location.href = '/server/{}/notifications/remove/twitch/' + id;
    }}
}}

function removeYouTubeCreator(id) {{
    if (confirm('Remove this YouTube creator?')) {{
        window.location.href = '/server/{}/notifications/remove/youtube/' + id;
    }}
}}
</script>

</body>

</html>"#,
        guild_name,
        html_escape(&guild.id),
        twitch_streamers_html,
        html_escape(&guild.id),
        youtube_creators_html,
        html_escape(&guild.id),
        html_escape(&guild.id),
        html_escape(&guild.id),
    );

    Html(crate::dashboard::theme::legacy(&html, &guild_id, "Notifications")).into_response()
}

pub async fn save(
    State(state): State<DashboardState>,
    headers: HeaderMap,
    Path(guild_id): Path<String>,
    Form(form): Form<NotificationsForm>,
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

    let mut settings: NotificationSettings =
        match storage::load_json(
            guild_id_number,
            "notifications.json",
        ) {
            Ok(Some(settings)) => settings,

            Ok(None) => NotificationSettings::default(),

            Err(error) => {
                eprintln!(
                    "Failed to load notification settings: {:?}",
                    error
                );

                NotificationSettings::default()
            }
        };

    if let (Some(username), Some(channel_id)) = (form.twitch_username, form.twitch_channel_id) {
        let channel_id_parsed = match channel_id.parse::<u64>() {
            Ok(id) => id,
            Err(_) => {
                return Html("❌ Invalid Discord channel ID.").into_response();
            }
        };

        let streamer = TwitchStreamer {
            username: username.trim().to_string(),
            discord_channel_id: channel_id_parsed,
            enabled: form.twitch_enabled.is_some(),
        };

        let streamer_id = format!("twitch_{}", streamer.username.to_lowercase());
        settings.twitch_streamers.insert(streamer_id, streamer);
    }

    if let (Some(yt_channel_id), Some(discord_channel_id)) = (form.youtube_channel_id, form.youtube_discord_channel_id) {
        let discord_channel_id_parsed = match discord_channel_id.parse::<u64>() {
            Ok(id) => id,
            Err(_) => {
                return Html("❌ Invalid Discord channel ID.").into_response();
            }
        };

        let creator = YouTubeCreator {
            channel_id: yt_channel_id.trim().to_string(),
            discord_channel_id: discord_channel_id_parsed,
            notify_livestreams: form.youtube_notify_livestreams.is_some(),
            notify_uploads: form.youtube_notify_uploads.is_some(),
            enabled: form.youtube_enabled.is_some(),
        };

        let creator_id = format!("youtube_{}", creator.channel_id);
        settings.youtube_creators.insert(creator_id, creator);
    }

    if let Err(error) = storage::save_json(
        guild_id_number,
        "notifications.json",
        &settings,
    ) {
        eprintln!(
            "Failed to save notification settings: {:?}",
            error
        );

        return Html(
            "❌ Failed to save notification settings.",
        )
        .into_response();
    }

    Redirect::to(
        &format!(
            "/server/{}/notifications",
            guild_id
        )
    )
    .into_response()
}

pub async fn remove_twitch(
    State(state): State<DashboardState>,
    headers: HeaderMap,
    Path((guild_id, streamer_id)): Path<(String, String)>,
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

    let mut settings: NotificationSettings =
        match storage::load_json(guild_id_number, "notifications.json") {
            Ok(Some(settings)) => settings,
            Ok(None) => NotificationSettings::default(),
            Err(error) => {
                eprintln!("Failed to load notification settings: {:?}", error);
                NotificationSettings::default()
            }
        };

    settings.twitch_streamers.remove(&streamer_id);

    if let Err(error) = storage::save_json(guild_id_number, "notifications.json", &settings) {
        eprintln!("Failed to save notification settings: {:?}", error);
        return Html("❌ Failed to remove streamer.").into_response();
    }

    Redirect::to(&format!("/server/{}/notifications", guild_id)).into_response()
}

pub async fn remove_youtube(
    State(state): State<DashboardState>,
    headers: HeaderMap,
    Path((guild_id, creator_id)): Path<(String, String)>,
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

    let mut settings: NotificationSettings =
        match storage::load_json(guild_id_number, "notifications.json") {
            Ok(Some(settings)) => settings,
            Ok(None) => NotificationSettings::default(),
            Err(error) => {
                eprintln!("Failed to load notification settings: {:?}", error);
                NotificationSettings::default()
            }
        };

    settings.youtube_creators.remove(&creator_id);

    if let Err(error) = storage::save_json(guild_id_number, "notifications.json", &settings) {
        eprintln!("Failed to save notification settings: {:?}", error);
        return Html("❌ Failed to remove creator.").into_response();
    }

    Redirect::to(&format!("/server/{}/notifications", guild_id)).into_response()
}
