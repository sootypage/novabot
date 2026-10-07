use axum::{
    extract::{Path, State},
    http::HeaderMap,
    response::{Html, IntoResponse, Redirect, Response},
};

use crate::dashboard::{
    helpers::{
        bot_is_in_guild,
        get_session,
        get_user_guild,
        html_escape,
    },
    state::DashboardState,
};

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
                r##"<!DOCTYPE html>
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
</html>"##
                    .to_string(),
            )
            .into_response();
        }
    };

    if !bot_is_in_guild(&state, &guild_id).await {
        return Html(
            format!(
                r##"<!DOCTYPE html>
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
            You have permission to manage this server as
            <strong>{}</strong>.
        </p>

        <p>
            <a href="/dashboard">
                ← Back to Dashboard
            </a>
        </p>

    </div>

</body>
</html>"##,
                html_escape(&guild.name),
                html_escape(&guild.name),
                if guild.owner {
                    "Server Owner"
                } else {
                    "Administrator"
                }
            ),
        )
        .into_response();
    }

    let guild_name = html_escape(&guild.name);

    let permission_text = if guild.owner {
        "Server Owner"
    } else {
        "Administrator"
    };

    let guild_id_escaped = html_escape(&guild.id);

    let html = format!(
        r##"<!DOCTYPE html>
<html>

<head>

    <meta charset="UTF-8">

    <meta
        name="viewport"
        content="width=device-width, initial-scale=1.0"
    >

    <title>{} - Nova Dashboard</title>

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
            font-size: 24px;
        }}

        .header a {{
            color: #93c5fd;
            text-decoration: none;
        }}

        .container {{
            max-width: 1100px;
            margin: 40px auto;
            padding: 0 20px;
        }}

        .server-header {{
            background: #1e293b;
            padding: 30px;
            border-radius: 16px;
            margin-bottom: 25px;
            border: 1px solid #334155;
        }}

        .server-header h2 {{
            margin-top: 0;
            font-size: 32px;
        }}

        .permission {{
            color: #93c5fd;
        }}

        .connected {{
            display: inline-block;
            margin-top: 10px;
            padding: 8px 12px;
            background: #064e3b;
            color: #6ee7b7;
            border-radius: 999px;
            font-size: 14px;
        }}

        .grid {{
            display: grid;

            grid-template-columns:
                repeat(
                    auto-fit,
                    minmax(300px, 1fr)
                );

            gap: 20px;
        }}

        .card {{
            background: #1e293b;

            padding: 25px;

            border-radius: 16px;

            border: 1px solid #334155;

            transition:
                transform 0.15s ease,
                border-color 0.15s ease;
        }}

        .card:hover {{
            transform: translateY(-3px);
            border-color: #64748b;
        }}

        .card h3 {{
            margin-top: 0;
            font-size: 21px;
        }}

        .card p {{
            color: #cbd5e1;
            line-height: 1.5;
            min-height: 48px;
        }}

        .button {{
            display: inline-block;

            margin-top: 10px;

            padding: 10px 16px;

            background: #2563eb;

            color: white;

            text-decoration: none;

            border-radius: 8px;

            font-weight: bold;
        }}

        .button:hover {{
            background: #1d4ed8;
        }}

        .back {{
            display: inline-block;

            margin-bottom: 20px;

            color: #93c5fd;

            text-decoration: none;
        }}

        .icon {{
            font-size: 30px;
            margin-bottom: 10px;
        }}

    </style>

</head>

<body>

    <div class="header">

        <h1>
            🤖 Nova Dashboard
        </h1>

        <a href="/logout">
            Logout
        </a>

    </div>

    <div class="container">

        <a
            class="back"
            href="/dashboard"
        >
            ← Back to Servers
        </a>

        <div class="server-header">

            <h2>
                🛡️ {}
            </h2>

            <p>
                You can manage this server because you are:
                <strong class="permission">
                    {}
                </strong>
            </p>

            <span class="connected">
                ● NovaBot is installed and connected
            </span>

        </div>

        <div class="grid">

            <!-- GENERAL SETTINGS -->

            <div class="card">

                <div class="icon">
                    ⚙️
                </div>

                <h3>
                    Server Settings
                </h3>

                <p>
                    Configure the general settings for
                    NovaBot on this server.
                </p>

                <a
                    class="button"
                    href="/server/{}/settings"
                >
                    Manage Settings
                </a>

            </div>


            <!-- MODERATION -->

            <div class="card">

                <div class="icon">
                    🛡️
                </div>

                <h3>
                    Moderation
                </h3>

                <p>
                    Configure moderation features,
                    warnings, logging and other
                    moderation settings.
                </p>

                <a
                    class="button"
                    href="/server/{}/moderation"
                >
                    Configure Moderation
                </a>

            </div>


            <!-- WELCOME -->

            <div class="card">

                <div class="icon">
                    👋
                </div>

                <h3>
                    Welcome System
                </h3>

                <p>
                    Configure welcome messages and
                    the channel new members should
                    be welcomed in.
                </p>

                <a
                    class="button"
                    href="/server/{}/welcome"
                >
                    Configure Welcome
                </a>

            </div>


            <!-- VERIFICATION -->

            <div class="card">

                <div class="icon">
                    🛡️
                </div>

                <h3>
                    Verification
                </h3>

                <p>
                    Configure member verification,
                    verification channels and
                    verification roles.
                </p>

                <a
                    class="button"
                    href="/server/{}/verification"
                >
                    Configure Verification
                </a>

            </div>


            <!-- COMMANDS -->

            <div class="card">

                <div class="icon">
                    ⚡
                </div>

                <h3>
                    Commands
                </h3>

                <p>
                    Enable or disable individual
                    NovaBot commands for this server.
                </p>

                <a
                    class="button"
                    href="/server/{}/commands"
                >
                    Configure Commands
                </a>

            </div>


            <!-- ECONOMY -->

            <div class="card">

                <div class="icon">
                    💰
                </div>

                <h3>
                    Economy
                </h3>

                <p>
                    Configure the server economy,
                    shop, balances and other
                    economy features.
                </p>

                <span class="button">
                    Coming Soon
                </span>

            </div>


            <!-- MUSIC -->

            <div class="card">

                <div class="icon">
                    🎵
                </div>

                <h3>
                    Music
                </h3>

                <p>
                    Configure music and
                    voice-channel features.
                </p>

                <span class="button">
                    Coming Soon
                </span>

            </div>


            <!-- PERMISSIONS -->

            <div class="card">

                <div class="icon">
                    👥
                </div>

                <h3>
                    Permissions
                </h3>

                <p>
                    Configure ranks, permissions
                    and access to NovaBot commands.
                </p>

                <span class="button">
                    Coming Soon
                </span>

            </div>

        </div>

    </div>

</body>

</html>"##,
        guild_name,
        guild_name,
        permission_text,

        guild_id_escaped,
        guild_id_escaped,
        guild_id_escaped,
        guild_id_escaped,
        guild_id_escaped,
    );

    Html(html).into_response()
}