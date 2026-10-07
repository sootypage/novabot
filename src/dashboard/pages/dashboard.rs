use axum::{
    extract::State,
    http::HeaderMap,
    response::{Html, IntoResponse, Redirect, Response},
};

use crate::dashboard::{
    helpers::{
        bot_is_in_guild,
        get_guild_owner,
        get_session,
        guild_icon_url,
        html_escape,
    },
    state::DashboardState,
};

pub async fn page(
    State(state): State<DashboardState>,
    headers: HeaderMap,
) -> Response {
    let session = match get_session(&headers, &state) {
        Some(session) => session,
        None => {
            return Redirect::to("/login").into_response();
        }
    };

    let username = html_escape(
        session
            .user
            .global_name
            .as_deref()
            .unwrap_or(&session.user.username),
    );

    let manageable_guilds: Vec<_> = session
        .guilds
        .iter()
        .filter(|guild| guild.can_manage())
        .cloned()
        .collect();

    let mut server_cards = String::new();

    for guild in manageable_guilds {
        let guild_name = html_escape(&guild.name);

        let permission = if guild.owner {
            "👑 Server Owner"
        } else {
            "🛡️ Administrator"
        };

        let member_count = match guild.approximate_member_count {
            Some(count) => format!("👥 {} members", count),
            None => "👥 Member count unavailable".to_string(),
        };

        let icon_html = match guild_icon_url(&guild) {
            Some(url) => {
                let safe_url = html_escape(&url);

                format!(
                    r#"<img class="server-icon" src="{}" alt="Server Icon">"#,
                    safe_url
                )
            }

            None => {
                let first_letter = guild
                    .name
                    .chars()
                    .next()
                    .unwrap_or('?')
                    .to_uppercase()
                    .collect::<String>();

                format!(
                    r#"<div class="server-icon-placeholder">{}</div>"#,
                    html_escape(&first_letter)
                )
            }
        };

        let bot_installed =
            bot_is_in_guild(&state, &guild.id).await;

        let owner_text = if guild.owner {
            "👑 You own this server".to_string()
        } else if bot_installed {
            match get_guild_owner(&state, &guild.id).await {
                Some(owner) => {
                    format!(
                        "👑 Owner: {}",
                        html_escape(&owner)
                    )
                }

                None => {
                    "👑 Owner: Unable to retrieve".to_string()
                }
            }
        } else {
            "👑 Owner: Install NovaBot to view".to_string()
        };

        let status_class;
        let status_text;

        if bot_installed {
            status_class = "online";
            status_text = "● NovaBot is installed";
        } else {
            status_class = "offline";
            status_text = "● NovaBot is not installed";
        }

        let action_html = if bot_installed {
            format!(
                r#"
                <a class="button manage" href="/server/{}">
                    ⚙️ Manage Server
                </a>
                "#,
                guild.id
            )
        } else {
            format!(
                r#"
                <a class="button install" href="/server/{}">
                    🤖 NovaBot Not Installed
                </a>
                "#,
                guild.id
            )
        };

        server_cards.push_str(&format!(
            r#"
            <div class="server-card">

                <div class="server-top">

                    {}

                    <div class="server-name-area">

                        <h2>{}</h2>

                        <div class="permission">
                            {}
                        </div>

                    </div>

                </div>

                <div class="server-info">

                    <div>
                        {}
                    </div>

                    <div>
                        {}
                    </div>

                </div>

                <div class="server-status">

                    <span class="status {}">
                        {}
                    </span>

                </div>

                {}

            </div>
            "#,
            icon_html,
            guild_name,
            permission,
            member_count,
            owner_text,
            status_class,
            status_text,
            action_html
        ));
    }

    if server_cards.is_empty() {
        server_cards = r#"
            <div class="empty">

                <h2>🔍 No Manageable Servers</h2>

                <p>
                    We couldn't find any Discord servers where
                    you are the owner or have Administrator permission.
                </p>

            </div>
        "#
        .to_string();
    }

    let html = format!(
        r#"
<!DOCTYPE html>
<html>

<head>

    <meta charset="UTF-8">

    <meta
        name="viewport"
        content="width=device-width, initial-scale=1.0"
    >

    <title>Dashboard - NovaBot</title>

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

        .header {{
            background: #111827;
            border-bottom: 1px solid #334155;
            padding: 18px 30px;

            display: flex;
            align-items: center;
            justify-content: space-between;
        }}

        .brand {{
            font-size: 24px;
            font-weight: bold;
        }}

        .user {{
            display: flex;
            align-items: center;
            gap: 15px;
        }}

        .logout {{
            color: #93c5fd;
            text-decoration: none;
        }}

        .container {{
            max-width: 1200px;
            margin: 40px auto;
            padding: 0 20px;
        }}

        .welcome {{
            margin-bottom: 30px;
        }}

        .welcome h1 {{
            margin-bottom: 8px;
            font-size: 34px;
        }}

        .welcome p {{
            color: #94a3b8;
            font-size: 17px;
        }}

        .servers {{
            display: grid;
            grid-template-columns: repeat(
                auto-fit,
                minmax(330px, 1fr)
            );
            gap: 22px;
        }}

        .server-card {{
            background: #1e293b;
            border: 1px solid #334155;
            border-radius: 18px;
            padding: 24px;

            transition:
                transform 0.15s ease,
                border-color 0.15s ease;
        }}

        .server-card:hover {{
            transform: translateY(-3px);
            border-color: #64748b;
        }}

        .server-top {{
            display: flex;
            align-items: center;
            gap: 16px;
        }}

        .server-icon {{
            width: 72px;
            height: 72px;
            border-radius: 18px;
            object-fit: cover;
            flex-shrink: 0;
        }}

        .server-icon-placeholder {{
            width: 72px;
            height: 72px;
            border-radius: 18px;

            background: #334155;

            display: flex;
            align-items: center;
            justify-content: center;

            font-size: 28px;
            font-weight: bold;

            flex-shrink: 0;
        }}

        .server-name-area {{
            min-width: 0;
        }}

        .server-name-area h2 {{
            margin: 0 0 8px;
            font-size: 22px;

            overflow: hidden;
            text-overflow: ellipsis;
            white-space: nowrap;
        }}

        .permission {{
            color: #93c5fd;
            font-size: 14px;
        }}

        .server-info {{
            margin-top: 22px;

            display: flex;
            flex-direction: column;

            gap: 9px;

            color: #cbd5e1;
        }}

        .server-status {{
            margin-top: 18px;
        }}

        .status {{
            display: inline-block;

            padding: 7px 11px;

            border-radius: 999px;

            font-size: 13px;
        }}

        .status.online {{
            background: #064e3b;
            color: #6ee7b7;
        }}

        .status.offline {{
            background: #451a03;
            color: #fbbf24;
        }}

        .button {{
            display: block;

            margin-top: 20px;

            padding: 12px 15px;

            text-align: center;

            border-radius: 9px;

            text-decoration: none;

            font-weight: bold;
        }}

        .manage {{
            background: #2563eb;
            color: white;
        }}

        .manage:hover {{
            background: #1d4ed8;
        }}

        .install {{
            background: #374151;
            color: #fbbf24;
        }}

        .install:hover {{
            background: #4b5563;
        }}

        .empty {{
            background: #1e293b;

            border: 1px solid #334155;

            border-radius: 18px;

            padding: 50px;

            text-align: center;
        }}

        .empty p {{
            color: #94a3b8;
        }}

    </style>

</head>

<body>

    <header class="header">

        <div class="brand">
            🤖 NovaBot Dashboard
        </div>

        <div class="user">

            <span>
                {}
            </span>

            <a class="logout" href="/logout">
                Logout
            </a>

        </div>

    </header>

    <main class="container">

        <section class="welcome">

            <h1>Your Servers</h1>

            <p>
                Manage the Discord servers where you are
                the owner or an Administrator.
            </p>

        </section>

        <section class="servers">

            {}

        </section>

    </main>

</body>

</html>
"#,
        username,
        server_cards
    );

    Html(html).into_response()
}