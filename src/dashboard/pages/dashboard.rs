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
        None => return Redirect::to("/login").into_response(),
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

    let server_count = manageable_guilds.len();
    let mut server_cards = String::new();
    let mut installed_count = 0usize;

    for guild in manageable_guilds {
        let guild_id = html_escape(&guild.id);
        let guild_name = html_escape(&guild.name);

        let permission = if guild.owner {
            "Server Owner"
        } else {
            "Administrator"
        };

        let member_count = match guild.approximate_member_count {
            Some(count) => format!("{count} members"),
            None => "Member count unavailable".to_string(),
        };

        let icon_html = match guild_icon_url(&guild) {
            Some(url) => {
                let safe_url = html_escape(&url);

                format!(
                    r#"<img class="server-icon" src="{}" alt="Server icon">"#,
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

        let bot_installed = bot_is_in_guild(&state, &guild.id).await;

        let owner_text = if guild.owner {
            "You own this server".to_string()
        } else if bot_installed {
            match get_guild_owner(&state, &guild.id).await {
                Some(owner) => {
                    format!("Server owner: {}", html_escape(&owner))
                }
                None => "Server owner unavailable".to_string(),
            }
        } else {
            "Invite NovaBot to get started".to_string()
        };

        let status_html = if bot_installed {
            installed_count += 1;

            r#"<span class="status online">
                <span class="status-dot"></span> NovaBot installed
            </span>"#
                .to_string()
        } else {
            r#"<span class="status offline">
                <span class="status-dot"></span> NovaBot not installed
            </span>"#
                .to_string()
        };

        let action_html = if bot_installed {
            format!(
                r#"<a class="button manage" href="/server/{guild_id}">
                    Manage server <span aria-hidden="true">&rarr;</span>
                </a>"#
            )
        } else {
            let invite_url = format!(
                "https://discord.com/oauth2/authorize?client_id={}&permissions=8&scope=bot%20applications.commands&guild_id={}&disable_guild_select=true",
                urlencoding::encode(&state.client_id),
                urlencoding::encode(&guild.id)
            );

            format!(
                r#"<a class="button invite" href="{}" target="_blank" rel="noopener noreferrer">
                    Invite NovaBot <span aria-hidden="true">&rarr;</span>
                </a>"#,
                html_escape(&invite_url)
            )
        };

        let card_content = if bot_installed {
            format!(
                r#"
                <a class="card-main" href="/server/{guild_id}" aria-label="Configure {guild_name}">
                    <div class="server-top">
                        {icon_html}
                        <div class="server-name-area">
                            <h2>{guild_name}</h2>
                            <span class="permission">
                                <span class="permission-icon">&#10003;</span>
                                {permission}
                            </span>
                        </div>
                        <span class="card-arrow" aria-hidden="true">&rarr;</span>
                    </div>

                    <div class="server-info">
                        <span><span class="info-icon">&#9823;</span> {member_count}</span>
                        <span><span class="info-icon">&#9813;</span> {owner_text}</span>
                    </div>

                    <div class="server-status">{status_html}</div>
                </a>
                {action_html}
                "#
            )
        } else {
            format!(
                r#"
                <div class="card-main">
                    <div class="server-top">
                        {icon_html}
                        <div class="server-name-area">
                            <h2>{guild_name}</h2>
                            <span class="permission">
                                <span class="permission-icon">&#10003;</span>
                                {permission}
                            </span>
                        </div>
                    </div>

                    <div class="server-info">
                        <span><span class="info-icon">&#9823;</span> {member_count}</span>
                        <span><span class="info-icon">&#9813;</span> {owner_text}</span>
                    </div>

                    <div class="server-status">{status_html}</div>
                </div>
                {action_html}
                "#
            )
        };

        server_cards.push_str(&format!(
            r#"<article class="server-card">{card_content}</article>"#
        ));
    }

    if server_cards.is_empty() {
        server_cards = r#"
            <div class="empty-state">
                <div class="empty-icon">&#128172;</div>
                <h2>No servers found</h2>
                <p>
                    We couldn't find any servers where you are the owner
                    or have Administrator permissions.
                </p>
                <a class="button secondary" href="https://discord.com/channels/@me">
                    Open Discord
                </a>
            </div>
        "#
        .to_string();
    }

    let server_label = if server_count == 1 {
        "server"
    } else {
        "servers"
    };

    let html = format!(
        r##"<!DOCTYPE html>
<html lang="en">
<head>
    <meta charset="UTF-8">
    <meta name="viewport" content="width=device-width, initial-scale=1.0">
    <meta name="theme-color" content="#111318">
    <title>NovaBot Dashboard</title>

    <style>
        * {{
            box-sizing: border-box;
        }}

        :root {{
            color-scheme: dark;
            --background: #111318;
            --panel: #191b23;
            --panel-hover: #20232e;
            --border: #2d303b;
            --muted: #a1a6b8;
            --text: #f5f6fb;
            --accent: #5865f2;
            --accent-hover: #4752c4;
            --green: #3ba55c;
        }}

        body {{
            margin: 0;
            min-height: 100vh;
            background:
                radial-gradient(ellipse at 50% -20%, #29316b 0%, transparent 55%),
                var(--background);
            color: var(--text);
            font-family: Inter, "Segoe UI", Arial, sans-serif;
        }}

        a {{
            color: inherit;
        }}

        .header {{
            position: sticky;
            top: 0;
            z-index: 10;
            display: flex;
            align-items: center;
            justify-content: space-between;
            gap: 18px;
            padding: 15px 5%;
            background: rgba(17, 19, 24, .92);
            border-bottom: 1px solid var(--border);
            backdrop-filter: blur(16px);
        }}

        .brand {{
            display: flex;
            align-items: center;
            gap: 12px;
            min-width: 0;
            text-decoration: none;
        }}

        .brand-icon {{
            display: grid;
            place-items: center;
            width: 43px;
            height: 43px;
            flex-shrink: 0;
            border-radius: 13px;
            background: linear-gradient(135deg, #7380ff, #5865f2 65%, #7a50db);
            box-shadow: 0 5px 22px #5865f233;
            font-size: 23px;
        }}

        .brand-name {{
            font-size: 18px;
            font-weight: 800;
            letter-spacing: -.4px;
        }}

        .brand-subtitle {{
            margin-top: 3px;
            color: var(--muted);
            font-size: 12px;
        }}

        .user {{
            display: flex;
            align-items: center;
            justify-content: flex-end;
            gap: 15px;
        }}

        .user-name {{
            max-width: 220px;
            overflow: hidden;
            color: #e2e5f1;
            text-overflow: ellipsis;
            white-space: nowrap;
            font-size: 14px;
        }}

        .logout {{
            padding: 9px 13px;
            border: 1px solid var(--border);
            border-radius: 9px;
            color: #e4e6f0;
            text-decoration: none;
            font-size: 13px;
            font-weight: 650;
            transition: background .15s;
        }}

        .logout:hover {{
            background: var(--panel-hover);
        }}

        .container {{
            width: min(1160px, 92%);
            margin: 0 auto;
            padding: 48px 0 70px;
        }}

        .eyebrow {{
            display: inline-flex;
            align-items: center;
            gap: 8px;
            padding: 7px 11px;
            border: 1px solid #5865f244;
            border-radius: 999px;
            background: #5865f218;
            color: #b7bdff;
            font-size: 12px;
            font-weight: 700;
            letter-spacing: .4px;
        }}

        .eyebrow-dot {{
            width: 7px;
            height: 7px;
            border-radius: 50%;
            background: #8790ff;
            box-shadow: 0 0 9px #8790ff;
        }}

        .welcome {{
            margin-bottom: 30px;
        }}

        .welcome h1 {{
            margin: 18px 0 10px;
            font-size: clamp(30px, 5vw, 43px);
            font-weight: 850;
            letter-spacing: -1.5px;
        }}

        .welcome p {{
            max-width: 650px;
            margin: 0;
            color: var(--muted);
            line-height: 1.7;
            font-size: 15px;
        }}

        .stats {{
            display: grid;
            grid-template-columns: repeat(3, minmax(0, 1fr));
            gap: 15px;
            margin: 30px 0 40px;
        }}

        .stat {{
            display: flex;
            align-items: center;
            gap: 14px;
            padding: 20px;
            border: 1px solid var(--border);
            border-radius: 15px;
            background: #191b23dd;
        }}

        .stat-icon {{
            display: grid;
            place-items: center;
            width: 43px;
            height: 43px;
            flex-shrink: 0;
            border-radius: 12px;
            background: #5865f222;
            color: #aeb5ff;
            font-size: 21px;
        }}

        .stat-label {{
            color: var(--muted);
            font-size: 12px;
        }}

        .stat-value {{
            margin-top: 5px;
            font-size: 23px;
            font-weight: 800;
        }}

        .section-heading {{
            display: flex;
            align-items: flex-end;
            justify-content: space-between;
            gap: 15px;
            margin-bottom: 18px;
        }}

        .section-heading h2 {{
            margin: 0;
            font-size: 22px;
            letter-spacing: -.5px;
        }}

        .section-heading p {{
            margin: 7px 0 0;
            color: var(--muted);
            font-size: 13px;
        }}

        .server-count {{
            padding: 7px 10px;
            border-radius: 8px;
            background: #252837;
            color: #c4c9dc;
            font-size: 12px;
            white-space: nowrap;
        }}

        .servers {{
            display: grid;
            grid-template-columns: repeat(3, minmax(0, 1fr));
            gap: 17px;
        }}

        .server-card {{
            min-width: 0;
            padding: 20px;
            border: 1px solid var(--border);
            border-radius: 16px;
            background: linear-gradient(160deg, #1c1f29, #181a22);
            transition: transform .18s ease, border-color .18s ease, background .18s ease;
        }}

        .server-card:hover {{
            transform: translateY(-3px);
            border-color: #5865f288;
            background: linear-gradient(160deg, #222535, #191b25);
        }}

        .card-main {{
            display: block;
            color: inherit;
            text-decoration: none;
            outline-offset: 5px;
        }}

        .server-top {{
            display: flex;
            align-items: center;
            gap: 13px;
            min-width: 0;
        }}

        .server-icon,
        .server-icon-placeholder {{
            display: grid;
            place-items: center;
            width: 59px;
            height: 59px;
            flex-shrink: 0;
            border-radius: 17px;
            object-fit: cover;
        }}

        .server-icon-placeholder {{
            background: linear-gradient(135deg, #626ff4, #8055ca);
            color: white;
            font-size: 25px;
            font-weight: 800;
        }}

        .server-name-area {{
            min-width: 0;
            flex: 1;
        }}

        .server-name-area h2 {{
            margin: 0 0 8px;
            overflow-wrap: anywhere;
            font-size: 16px;
            line-height: 1.35;
            font-weight: 750;
        }}

        .permission {{
            display: inline-flex;
            align-items: center;
            gap: 5px;
            color: #b6bdff;
            font-size: 11px;
            font-weight: 650;
        }}

        .permission-icon {{
            display: grid;
            place-items: center;
            width: 15px;
            height: 15px;
            border-radius: 50%;
            background: #5865f230;
            font-size: 10px;
        }}

        .card-arrow {{
            align-self: flex-start;
            color: #8d94ac;
            font-size: 21px;
            transition: transform .15s;
        }}

        .card-main:hover .card-arrow {{
            transform: translateX(3px);
            color: #aeb5ff;
        }}

        .server-info {{
            display: flex;
            flex-direction: column;
            gap: 10px;
            margin-top: 22px;
            padding-top: 16px;
            border-top: 1px solid #2d303b;
            color: #b7bdcc;
            font-size: 12px;
        }}

        .info-icon {{
            display: inline-block;
            width: 21px;
            color: #9299b5;
            text-align: center;
        }}

        .server-status {{
            margin-top: 17px;
        }}

        .status {{
            display: inline-flex;
            align-items: center;
            gap: 7px;
            padding: 7px 9px;
            border-radius: 7px;
            font-size: 11px;
            font-weight: 700;
        }}

        .status.online {{
            background: #3ba55c18;
            color: #67d995;
        }}

        .status.offline {{
            background: #e6a23c18;
            color: #f2c36b;
        }}

        .status-dot {{
            width: 7px;
            height: 7px;
            border-radius: 50%;
            background: currentColor;
        }}

        .button {{
            display: flex;
            align-items: center;
            justify-content: center;
            gap: 9px;
            width: 100%;
            margin-top: 19px;
            padding: 12px 14px;
            border: 1px solid transparent;
            border-radius: 9px;
            text-decoration: none;
            text-align: center;
            font-size: 13px;
            font-weight: 750;
            transition: background .15s, transform .15s;
        }}

        .button:hover {{
            transform: translateY(-1px);
        }}

        .manage {{
            background: var(--accent);
            color: white;
        }}

        .manage:hover {{
            background: var(--accent-hover);
        }}

        .invite {{
            background: #292b3c;
            border-color: #3a3e59;
            color: #c7ccff;
        }}

        .invite:hover {{
            background: #343750;
        }}

        .secondary {{
            display: inline-flex;
            width: auto;
            background: #252837;
            border-color: var(--border);
            color: white;
        }}

        .empty-state {{
            grid-column: 1 / -1;
            padding: 55px 25px;
            border: 1px dashed #414556;
            border-radius: 16px;
            background: #191b23aa;
            text-align: center;
        }}

        .empty-icon {{
            font-size: 37px;
        }}

        .empty-state h2 {{
            margin: 16px 0 9px;
        }}

        .empty-state p {{
            max-width: 520px;
            margin: 0 auto 15px;
            color: var(--muted);
            line-height: 1.7;
            font-size: 14px;
        }}

        .footer {{
            padding-top: 28px;
            margin-top: 45px;
            border-top: 1px solid var(--border);
            color: #81879b;
            text-align: center;
            font-size: 12px;
        }}

        .footer a {{
            color: #b7bdff;
            text-decoration: none;
        }}

        .footer a:hover {{
            text-decoration: underline;
        }}

        @media (max-width: 900px) {{
            .servers {{
                grid-template-columns: repeat(2, minmax(0, 1fr));
            }}

            .container {{
                padding-top: 35px;
            }}
        }}

        @media (max-width: 600px) {{
            .header {{
                padding: 12px 4%;
            }}

            .brand-name {{
                font-size: 15px;
            }}

            .brand-subtitle {{
                display: none;
            }}

            .brand-icon {{
                width: 38px;
                height: 38px;
            }}

            .user {{
                gap: 9px;
            }}

            .user-name {{
                max-width: 105px;
                font-size: 12px;
            }}

            .logout {{
                padding: 8px 10px;
                font-size: 12px;
            }}

            .container {{
                width: 92%;
                padding-top: 30px;
            }}

            .stats {{
                grid-template-columns: 1fr;
                gap: 10px;
                margin: 24px 0 32px;
            }}

            .stat {{
                padding: 14px;
            }}

            .servers {{
                grid-template-columns: 1fr;
            }}

            .welcome h1 {{
                letter-spacing: -.8px;
            }}
        }}

        @media (prefers-reduced-motion: reduce) {{
            *,
            *::before,
            *::after {{
                scroll-behavior: auto !important;
                transition: none !important;
            }}
        }}
    </style>
</head>

<body>
    <header class="header">
        <a class="brand" href="/">
            <span class="brand-icon" aria-hidden="true">&#129302;</span>
            <span>
                <span class="brand-name">NovaBot Dashboard</span>
                <span class="brand-subtitle">Your Discord server control centre</span>
            </span>
        </a>

        <div class="user">
            <span class="user-name">{username}</span>
            <a class="logout" href="/logout">Log out</a>
        </div>
    </header>

    <main class="container">
        <section class="welcome">
            <span class="eyebrow">
                <span class="eyebrow-dot"></span>
                DASHBOARD
            </span>

            <h1>Welcome back, {username}!</h1>

            <p>
                Manage your Discord communities in one place.
                Choose a server below to configure NovaBot's settings,
                moderation, welcome messages and commands.
            </p>
        </section>

        <section class="stats" aria-label="Dashboard summary">
            <div class="stat">
                <div class="stat-icon" aria-hidden="true">&#127970;</div>
                <div>
                    <div class="stat-label">Manageable servers</div>
                    <div class="stat-value">{server_count}</div>
                </div>
            </div>

            <div class="stat">
                <div class="stat-icon" aria-hidden="true">&#129302;</div>
                <div>
                    <div class="stat-label">NovaBot installed</div>
                    <div class="stat-value">{installed_count}</div>
                </div>
            </div>

            <div class="stat">
                <div class="stat-icon" aria-hidden="true">&#9881;</div>
                <div>
                    <div class="stat-label">Available to configure</div>
                    <div class="stat-value">{installed_count}</div>
                </div>
            </div>
        </section>

        <section aria-labelledby="servers-title">
            <div class="section-heading">
                <div>
                    <h2 id="servers-title">Your servers</h2>
                    <p>Select a server to manage your bot settings.</p>
                </div>
                <span class="server-count">{server_count} {server_label}</span>
            </div>

            <div class="servers">
                {server_cards}
            </div>
        </section>

        <footer class="footer">
            <p>
                Powered by <strong>NovaBot</strong> ·
                <a href="https://github.com/sootypage/novabot"
                   target="_blank" rel="noopener noreferrer">GitHub</a>
            </p>
        </footer>
    </main>
</body>
</html>"##,
        username = username,
        server_count = server_count,
        installed_count = installed_count,
        server_label = server_label,
        server_cards = server_cards,
    );

    Html(html).into_response()
}