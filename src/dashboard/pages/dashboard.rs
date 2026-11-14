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
            "Server manager"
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
                <div class="empty-icon">Choose your community</div>
                <h2>No servers found</h2>
                <p>
                    We couldn't find any servers where you are the owner
                    or have Manage Server permissions.
                </p>
                <a class="button secondary" href="https://discord.com/channels/@me">
                    Open Discord
                </a>
            </div>
        "#
        .to_string();
    }

    let display_name = session.user.global_name.as_deref().unwrap_or(&session.user.username);
    Html(render_servers(display_name, &server_cards, server_count, installed_count)).into_response()
}

pub(crate) fn render_servers(username: &str, cards: &str, count: usize, installed: usize) -> String {
    use crate::dashboard::theme::{self, icon};
    let body = format!(r#"<section class="hero-banner"><div class="hero-copy"><h2>Welcome back, {}.</h2><p>A happier community starts with the little things. Choose a server and make it yours.</p></div><a class="button secondary" href="#your-servers">Choose a server {}</a></section><section class="stats" aria-label="Server summary"><div class="stat"><div class="stat-icon">{}</div><small>Your manageable servers</small><strong>{}</strong><div class="stat-caption">Your spaces on Discord</div></div><div class="stat"><div class="stat-icon">{}</div><small>NovaBot installed</small><strong>{}</strong><div class="stat-caption">Ready to configure</div></div><div class="stat"><div class="stat-icon">{}</div><small>Available to invite</small><strong>{}</strong><div class="stat-caption">Bring your next community along</div></div></section><section aria-labelledby="your-servers"><div class="section-heading"><div><h2 id="your-servers">Your servers</h2><p>Select a server to manage rewards, moderation and settings.</p></div><label class="search-field">{}<input type="search" data-server-search placeholder="Find a server…" aria-label="Find a server"></label></div><p class="server-count" data-search-count aria-live="polite">{} servers</p><div class="servers">{}</div><div class="empty-state" data-search-empty hidden><h2>No matching servers</h2><p>Try a different server name.</p></div></section>"#,
        html_escape(username), icon("arrow"), icon("servers"), count, icon("check"), installed, icon("welcome"), count.saturating_sub(installed), icon("search"), count, cards);
    theme::page(None, "servers", "Your servers", &body, Some(username))
}
