use crate::{
    commands::{economy::engine, server::settings::ServerSettings},
    dashboard::{
        helpers::{bot_is_in_guild, get_session, get_user_guild, html_escape as e},
        state::DashboardState,
        theme::{self, icon},
    },
    leveling,
    security::settings::SecuritySettings,
    storage,
};
use axum::{
    extract::{Path, State},
    http::HeaderMap,
    response::{Html, IntoResponse, Redirect, Response},
};

pub async fn page(
    State(state): State<DashboardState>,
    headers: HeaderMap,
    Path(id): Path<String>,
) -> Response {
    let Some(session) = get_session(&headers, &state) else {
        return Redirect::to("/login").into_response();
    };
    let Some(guild) = get_user_guild(&session, &id) else {
        return Html(theme::page(None, "servers", "Access denied", "<section class=\"card\"><h2>This server is not available</h2><p class=\"muted\">You need Manage Server permission to configure this community.</p><a class=\"button\" href=\"/dashboard\">Back to your servers</a></section>", None)).into_response();
    };
    let Some(number) = id.parse::<u64>().ok().filter(|&id| id > 0) else {
        return (axum::http::StatusCode::BAD_REQUEST, "Invalid server ID").into_response();
    };
    let username = session
        .user
        .global_name
        .as_deref()
        .unwrap_or(&session.user.username);
    if !bot_is_in_guild(&state, &id).await {
        let invite = format!("https://discord.com/oauth2/authorize?client_id={}&permissions=8&scope=bot%20applications.commands&guild_id={}&disable_guild_select=true", urlencoding::encode(&state.client_id), number);
        let body = format!("<section class=\"hero-banner\"><div class=\"hero-copy\"><h2>Let's get NovaBot settled in.</h2><p>Invite NovaBot to {} to unlock moderation, rewards and community tools.</p></div><a class=\"button\" href=\"{}\" target=\"_blank\" rel=\"noopener noreferrer\">Invite NovaBot {}</a></section>", e(&guild.name), e(&invite), icon("arrow"));
        return Html(theme::page(
            None,
            "servers",
            &guild.name,
            &body,
            Some(username),
        ))
        .into_response();
    }
    match Overview::load(number) {
        Ok(data) => Html(render_overview(&id, &guild.name, username, &data)).into_response(),
        Err(error) => crate::dashboard::feature_ui::error(&id, "Server overview", error),
    }
}

#[derive(Default)]
pub(crate) struct Overview {
    pub economy: engine::Data,
    pub levels: leveling::storage::Data,
    pub security: SecuritySettings,
    pub server: ServerSettings,
}
impl Overview {
    fn load(id: u64) -> anyhow::Result<Self> {
        Ok(Self {
            economy: engine::read(id)?,
            levels: leveling::storage::read(id)?,
            security: storage::load_json(id, "security.json")?.unwrap_or_default(),
            server: storage::load_json(id, "settings.json")?.unwrap_or_default(),
        })
    }
}

pub(crate) fn render_overview(id: &str, name: &str, username: &str, data: &Overview) -> String {
    let id = e(id);
    let total: u128 = data
        .economy
        .accounts
        .values()
        .map(|a| a.wallet as u128 + a.bank as u128)
        .sum();
    let stat = |label: &str, value: String, caption: &str, symbol: &str| {
        format!("<div class=\"stat\"><div class=\"stat-icon\">{}</div><small>{}</small><strong>{}</strong><div class=\"stat-caption\">{}</div></div>", icon(symbol), e(label), e(&value), e(caption))
    };
    let stats = [
        stat(
            "Economy members",
            data.economy.accounts.len().to_string(),
            "Members registered in this server",
            "economy",
        ),
        stat(
            "Coins in circulation",
            format!("{} {}", data.economy.settings.currency_symbol, total),
            "Wallets and bank savings combined",
            "economy",
        ),
        stat(
            "Tracked XP members",
            data.levels.users.len().to_string(),
            "Progress, one message at a time",
            "servers",
        ),
        stat(
            "Level reward roles",
            data.levels.settings.rewards.len().to_string(),
            "Milestones for your community",
            "leveling",
        ),
    ]
    .join("");
    let mut modules = String::new();
    for (key, title, description, accent) in [
        ("economy", "Economy & shop", "Set the pace of your server economy. Tune rewards, stock your shop and manage balances.", ""),
        ("leveling", "Leveling & roles", "Turn participation into progress with XP settings and automatic milestone roles.", "purple"),
        ("moderation", "Moderation", "Keep conversations welcoming with warnings, moderation logs and server controls.", "amber"),
        ("security", "Security", "Configure spam checks, join-flood protection, blocked links and scam-image detection.", ""),
        ("welcome", "Welcome messages", "Give every new member a warm welcome with a message that sounds like your server.", "purple"),
        ("verification", "Verification", "Help new arrivals find their place with verification messages and member roles.", "amber"),
        ("notifications", "Notifications", "Keep your community in the loop when your favorite creators go live or upload.", ""),
        ("commands", "Commands", "Decide which commands belong in your community, from games to moderation tools.", "purple"),
        ("settings", "Server settings", "Adjust the essentials and keep your server's NovaBot configuration in one place.", "amber"),
    ] {
        modules.push_str(&format!("<article class=\"module-card\"><div class=\"module-icon {}\">{}</div><h3>{}</h3><p>{}</p><a href=\"/server/{}/{}\">Configure {} {}</a></article>", accent, icon(key), e(title), e(description), id, key, e(title), icon("arrow")));
    }
    let mut checklist = String::new();
    for (done, label, target) in [
        (
            !data.levels.settings.rewards.is_empty(),
            "Add your first level reward",
            "leveling",
        ),
        (
            data.security.log_channel_id.is_some(),
            "Choose a security log channel",
            "security",
        ),
        (
            data.server.welcome_enabled,
            "Make new members feel welcome",
            "welcome",
        ),
        (
            data.security.anti_spam_enabled,
            "Turn on automatic spam checks",
            "security",
        ),
    ] {
        checklist.push_str(&format!("<li><a href=\"/server/{}/{}\"><span class=\"check-circle{}\">{}</span><span>{}</span>{}</a></li>", id, target, if done { " done" } else { "" }, if done { icon("check") } else { String::new() }, label, icon("arrow")));
    }
    let body = format!(
        r#"<section class="hero-banner"><div class="hero-copy"><span class="badge"><span class="badge-dot"></span> NovaBot installed</span><h2 style="margin-top:14px">A space worth coming back to.</h2><p>Welcome, {}. Make {} feel like home with the right rewards, a warm welcome and a little peace of mind.</p></div><a class="button secondary" href="/server/{}/settings">Server settings {}</a></section><section class="stats" aria-label="Community statistics">{}</section><div class="overview-columns"><section><div class="section-heading" style="margin-top:0"><div><h2>Make it your own</h2><p>Your community tools, all in one place.</p></div></div><div class="module-grid">{}</div></section><aside><section class="card"><h2>A great place to start</h2><p class="muted">Small touches that make a big difference.</p><ul class="checklist">{}</ul></section><section class="card"><h2>Grow your community</h2><a class="quick-link" href="/server/{}/economy">{}<span>Build your economy<small>Rewards, tools and a shop of your own</small></span></a><a class="quick-link" href="/server/{}/leveling">{}<span>Celebrate the milestones<small>A new level, a new role</small></span></a><p class="subtle-note">Need the command list? Type <code>!help</code> in your Discord server.</p></section></aside></div>"#,
        e(username),
        e(name),
        id,
        icon("arrow"),
        stats,
        modules,
        checklist,
        id,
        icon("economy"),
        id,
        icon("leveling")
    );
    theme::page(Some(&id), "overview", name, &body, Some(username))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn overview_uses_real_totals_and_has_no_placeholder_modules() {
        let mut data = Overview::default();
        data.economy.accounts.insert(
            "1".into(),
            engine::Account {
                wallet: 1200,
                bank: 300,
                ..Default::default()
            },
        );
        data.levels.settings.rewards.insert(1, 100);
        let html = render_overview("123", "<Community>", "<User>", &data);
        assert!(html.contains("1500"));
        assert!(html.contains("&lt;Community&gt;"));
        assert!(!html.contains("COMING SOON"));
        assert!(html.contains("href=\"/server/123/leveling\""));
        assert!(!html.contains("<Community>"));
    }
}
