use super::{
    helpers::{get_session, get_session_id, get_user_guild, html_escape},
    state::DashboardState,
};
use axum::{
    http::{HeaderMap, StatusCode},
    response::{Html, IntoResponse, Redirect, Response},
};
use serenity::all::{GuildId, Http, Member, PartialGuild, Permissions, UserId};
use sha2::{Digest, Sha256};

pub struct Access {
    pub id: GuildId,
    pub guild: PartialGuild,
    pub actor: Member,
    pub http: Http,
    pub csrf: String,
}

pub fn base_permissions(guild: &PartialGuild, member: &Member) -> Permissions {
    if member.user.id == guild.owner_id {
        return Permissions::all();
    }
    guild
        .roles
        .iter()
        .filter(|(id, _)| id.get() == guild.id.get() || member.roles.contains(id))
        .fold(Permissions::empty(), |permissions, (_, role)| {
            permissions | role.permissions
        })
}

pub async fn authorize(
    state: &DashboardState,
    headers: &HeaderMap,
    id: &str,
) -> Result<Access, Response> {
    let Some(session) = get_session(headers, state) else {
        return Err(Redirect::to("/login").into_response());
    };
    if get_user_guild(&session, id).is_none() {
        return Err((
            StatusCode::FORBIDDEN,
            "You need Manage Server to open this page.",
        )
            .into_response());
    }
    let parsed = id
        .parse::<u64>()
        .ok()
        .filter(|&id| id > 0)
        .ok_or_else(|| (StatusCode::BAD_REQUEST, "Invalid server ID").into_response())?;
    let user = session
        .user
        .id
        .parse::<u64>()
        .ok()
        .filter(|&id| id > 0)
        .ok_or_else(|| Redirect::to("/login").into_response())?;
    let guild_id = GuildId::new(parsed);
    let http = Http::new(&state.bot_token);
    let result = async {
        let guild = guild_id.to_partial_guild(&http).await?;
        let actor = guild_id.member(&http, UserId::new(user)).await?;
        Ok::<_, serenity::Error>((guild, actor))
    }
    .await;
    let (guild, actor) = result.map_err(|_| {
        (
            StatusCode::FORBIDDEN,
            "Could not verify your current server membership. Check bot access and sign in again.",
        )
            .into_response()
    })?;
    let permissions = base_permissions(&guild, &actor);
    if !permissions.intersects(Permissions::ADMINISTRATOR | Permissions::MANAGE_GUILD) {
        return Err((
            StatusCode::FORBIDDEN,
            "Your current roles do not allow managing this server.",
        )
            .into_response());
    }
    let session_id = get_session_id(headers).unwrap_or_default();
    let csrf = csrf_token(&session_id, &state.client_secret);
    Ok(Access {
        id: guild_id,
        guild,
        actor,
        http,
        csrf,
    })
}

fn csrf_token(session: &str, secret: &str) -> String {
    let mut hash = Sha256::new();
    hash.update(b"novabot-feature-forms-v1\0");
    hash.update(secret.as_bytes());
    hash.update(b"\0");
    hash.update(session.as_bytes());
    format!("{:x}", hash.finalize())
}

pub fn csrf(access: &Access, token: &str) -> anyhow::Result<()> {
    anyhow::ensure!(
        token == access.csrf,
        "This form expired or came from another session. Reload the dashboard and try again."
    );
    Ok(())
}

pub fn checked(value: bool) -> &'static str {
    if value {
        "checked"
    } else {
        ""
    }
}
pub fn hidden(access: &Access, action: &str) -> String {
    format!("<input type=\"hidden\" name=\"csrf\" value=\"{}\"><input type=\"hidden\" name=\"action\" value=\"{}\">", access.csrf, html_escape(action))
}
pub fn number(name: &str, label: &str, value: u64, min: u64, max: u64) -> String {
    format!("<label>{}<input type=\"number\" name=\"{}\" value=\"{}\" min=\"{}\" max=\"{}\" required></label>", html_escape(label), name, value, min, max)
}
pub fn toggle(name: &str, label: &str, enabled: bool) -> String {
    format!(
        "<label class=\"toggle\"><input type=\"checkbox\" name=\"{}\" {}> {}</label>",
        name,
        checked(enabled),
        html_escape(label)
    )
}

pub fn error(id: &str, title: &str, error: impl std::fmt::Display) -> Response {
    (StatusCode::BAD_REQUEST, Html(layout(id, title, &format!("<section class=\"card\"><h2>Could not save changes</h2><p class=\"notice\">{}</p><p>Use your browser's Back button to correct the form.</p></section>", html_escape(&error.to_string()))))).into_response()
}

pub fn layout(id: &str, title: &str, body: &str) -> String {
    super::theme::server(id, title, body)
}

#[cfg(test)]
pub(crate) fn test_access(id: u64) -> Access {
    use serenity::all::*;
    let mut guild = Guild::default();
    guild.id = GuildId::new(id);
    guild.name = "Test <Server>".into();
    guild.owner_id = UserId::new(id - 1);
    let mut actor = Member::default();
    actor.user.id = guild.owner_id;
    Access {
        id: guild.id,
        guild: guild.into(),
        actor,
        http: Http::new("unused-test-token"),
        csrf: csrf_token("test-session", "test-secret"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[tokio::test]
    async fn missing_or_forged_sessions_cannot_reach_management_pages() {
        let state = DashboardState {
            client: reqwest::Client::new(),
            client_id: "test".into(),
            client_secret: "test-secret".into(),
            redirect_uri: "http://localhost/callback".into(),
            bot_token: "unused".into(),
            sessions: Default::default(),
            oauth_states: Default::default(),
        };
        assert_eq!(
            authorize(&state, &HeaderMap::new(), "1")
                .await
                .err()
                .unwrap()
                .status(),
            StatusCode::SEE_OTHER
        );
        let mut headers = HeaderMap::new();
        headers.insert("cookie", "dashboard_session=forged".parse().unwrap());
        assert_eq!(
            authorize(&state, &headers, "1")
                .await
                .err()
                .unwrap()
                .status(),
            StatusCode::SEE_OTHER
        );
    }
    #[test]
    fn tokens_are_session_specific_and_layout_escapes_untrusted_titles() {
        assert_ne!(csrf_token("one", "secret"), csrf_token("two", "secret"));
        assert_ne!(csrf_token("one", "secret"), csrf_token("one", "different"));
        let html = layout("1", "<script>alert(1)</script>", "<p>Safe body</p>");
        assert!(!html.contains("<script>"));
        assert!(html.contains("&lt;script&gt;"));
        assert!(html.contains("/server/1/leveling"));
    }
}
