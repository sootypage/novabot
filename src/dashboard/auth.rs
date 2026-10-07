use axum::{
    extract::{Query, State},
    http::{header, HeaderValue},
    response::{Html, IntoResponse, Redirect, Response},
};
use serde::Deserialize;
use uuid::Uuid;

use crate::dashboard::state::{
    DashboardSession,
    DashboardState,
    DiscordGuild,
    DiscordUser,
};

#[derive(Debug, Deserialize)]
pub struct OAuthCallback {
    pub code: Option<String>,

    pub state: Option<String>,

    pub error: Option<String>,

    #[serde(default)]
    pub error_description: Option<String>,
}

#[derive(Debug, Deserialize)]
struct TokenResponse {
    access_token: String,
}

pub async fn login(
    State(state): State<DashboardState>,
) -> Response {
    let oauth_state = Uuid::new_v4().to_string();

    {
        let mut states = match state.oauth_states.write() {
            Ok(states) => states,

            Err(_) => {
                return error_page(
                    "Dashboard Error",
                    "The dashboard could not create an OAuth state.",
                );
            }
        };

        states.insert(oauth_state.clone(), ());
    }

    let client_id =
        url::form_urlencoded::byte_serialize(
            state.client_id.as_bytes()
        )
        .collect::<String>();

    let redirect_uri =
        url::form_urlencoded::byte_serialize(
            state.redirect_uri.as_bytes()
        )
        .collect::<String>();

    let authorize_url = format!(
        "https://discord.com/oauth2/authorize\
        ?client_id={}\
        &response_type=code\
        &redirect_uri={}\
        &scope=identify%20guilds\
        &state={}",
        client_id,
        redirect_uri,
        oauth_state
    );

    Redirect::to(&authorize_url).into_response()
}

pub async fn oauth_callback(
    State(state): State<DashboardState>,
    Query(query): Query<OAuthCallback>,
) -> Response {
    println!("=================================");
    println!("Discord OAuth callback received.");

    if let Some(error) = query.error {
        let description = query
            .error_description
            .unwrap_or_else(|| "Discord denied the login request.".to_string());

        eprintln!(
            "Discord OAuth error: {} - {}",
            error,
            description
        );

        return error_page(
            "Discord Login Failed",
            &format!(
                "{}: {}",
                error,
                description
            ),
        );
    }

    let code = match query.code {
        Some(code) if !code.is_empty() => code,

        _ => {
            return error_page(
                "Discord Login Failed",
                "Discord did not provide an authorization code.",
            );
        }
    };

    let oauth_state = match query.state {
        Some(state_value) if !state_value.is_empty() => state_value,

        _ => {
            return error_page(
                "Discord Login Failed",
                "Discord did not provide an OAuth state.",
            );
        }
    };

    {
        let mut states = match state.oauth_states.write() {
            Ok(states) => states,

            Err(_) => {
                return error_page(
                    "Dashboard Error",
                    "The dashboard could not validate the OAuth state.",
                );
            }
        };

        if states.remove(&oauth_state).is_none() {
            eprintln!(
                "Invalid OAuth state received: {}",
                oauth_state
            );

            return error_page(
                "Discord Login Failed",
                "The OAuth state was invalid or has already been used. Please start the login again.",
            );
        }
    }

    println!("OAuth state verified.");

    let token_response = match state
        .client
        .post("https://discord.com/api/v10/oauth2/token")
        .form(&[
            ("client_id", state.client_id.as_str()),
            ("client_secret", state.client_secret.as_str()),
            ("grant_type", "authorization_code"),
            ("code", code.as_str()),
            ("redirect_uri", state.redirect_uri.as_str()),
        ])
        .send()
        .await
    {
        Ok(response) => response,

        Err(error) => {
            eprintln!(
                "Failed to contact Discord token endpoint: {:?}",
                error
            );

            return error_page(
                "Discord Login Failed",
                "The dashboard could not contact Discord's OAuth service.",
            );
        }
    };

    if !token_response.status().is_success() {
        let status = token_response.status();

        let body = token_response
            .text()
            .await
            .unwrap_or_else(|_| "No error information.".to_string());

        eprintln!(
            "Discord token exchange failed: {} - {}",
            status,
            body
        );

        return error_page(
            "Discord Login Failed",
            &format!(
                "Discord rejected the OAuth request (HTTP {}). Please check the Client ID, Client Secret and Redirect URI.",
                status
            ),
        );
    }

    let token = match token_response
        .json::<TokenResponse>()
        .await
    {
        Ok(token) => token,

        Err(error) => {
            eprintln!(
                "Failed to parse Discord token response: {:?}",
                error
            );

            return error_page(
                "Discord Login Failed",
                "Discord returned an invalid OAuth response.",
            );
        }
    };

    println!("Discord OAuth token received.");

    let user_response = match state
        .client
        .get("https://discord.com/api/v10/users/@me")
        .bearer_auth(&token.access_token)
        .send()
        .await
    {
        Ok(response) => response,

        Err(error) => {
            eprintln!(
                "Failed to get Discord user: {:?}",
                error
            );

            return error_page(
                "Discord Login Failed",
                "The dashboard could not retrieve your Discord account.",
            );
        }
    };

    if !user_response.status().is_success() {
        let status = user_response.status();

        eprintln!(
            "Discord user request failed: {}",
            status
        );

        return error_page(
            "Discord Login Failed",
            "Discord did not allow the dashboard to retrieve your account.",
        );
    }

    let user = match user_response
        .json::<DiscordUser>()
        .await
    {
        Ok(user) => user,

        Err(error) => {
            eprintln!(
                "Failed to parse Discord user: {:?}",
                error
            );

            return error_page(
                "Discord Login Failed",
                "The dashboard received invalid user information from Discord.",
            );
        }
    };

    println!(
        "Logged in Discord user: {}",
        user.username
    );

    let guild_response = match state
        .client
        .get("https://discord.com/api/v10/users/@me/guilds?with_counts=true")
        .bearer_auth(&token.access_token)
        .send()
        .await
    {
        Ok(response) => response,

        Err(error) => {
            eprintln!(
                "Failed to get Discord guilds: {:?}",
                error
            );

            return error_page(
                "Discord Login Failed",
                "The dashboard could not retrieve your Discord servers.",
            );
        }
    };

    if !guild_response.status().is_success() {
        let status = guild_response.status();

        let body = guild_response
            .text()
            .await
            .unwrap_or_else(|_| "No error information.".to_string());

        eprintln!(
            "Discord guild request failed: {} - {}",
            status,
            body
        );

        return error_page(
            "Discord Login Failed",
            "Discord did not allow the dashboard to retrieve your servers.",
        );
    }

    let guilds = match guild_response
        .json::<Vec<DiscordGuild>>()
        .await
    {
        Ok(guilds) => guilds,

        Err(error) => {
            eprintln!(
                "Failed to parse Discord guilds: {:?}",
                error
            );

            return error_page(
                "Discord Login Failed",
                "The dashboard received invalid server information from Discord.",
            );
        }
    };

    println!(
        "Retrieved {} Discord servers.",
        guilds.len()
    );

    let session_id = Uuid::new_v4().to_string();

    {
        let mut sessions = match state.sessions.write() {
            Ok(sessions) => sessions,

            Err(_) => {
                return error_page(
                    "Dashboard Error",
                    "The dashboard could not create your login session.",
                );
            }
        };

        sessions.insert(
            session_id.clone(),
            DashboardSession {
                user,
                guilds,
            },
        );
    }

    let cookie = format!(
        "dashboard_session={}; HttpOnly; SameSite=Lax; Path=/",
        session_id
    );

    let mut response = Redirect::to("/dashboard").into_response();

    response.headers_mut().insert(
        header::SET_COOKIE,
        HeaderValue::from_str(&cookie)
            .expect("Generated dashboard cookie is invalid"),
    );

    println!("Login successful.");
    println!("Redirecting user to /dashboard");
    println!("=================================");

    response
}

pub async fn logout(
    State(state): State<DashboardState>,
    headers: axum::http::HeaderMap,
) -> Response {
    if let Some(session_id) =
        crate::dashboard::helpers::get_session_id(&headers)
    {
        if let Ok(mut sessions) = state.sessions.write() {
            sessions.remove(&session_id);
        }
    }

    let mut response = Redirect::to("/").into_response();

    response.headers_mut().insert(
        header::SET_COOKIE,
        HeaderValue::from_static(
            "dashboard_session=; HttpOnly; SameSite=Lax; Path=/; Max-Age=0",
        ),
    );

    response
}

fn error_page(
    title: &str,
    message: &str,
) -> Response {
    let title = crate::dashboard::helpers::html_escape(title);
    let message = crate::dashboard::helpers::html_escape(message);

    Html(format!(
        r##"<!DOCTYPE html>
<html>
<head>
    <meta charset="UTF-8">
    <meta name="viewport" content="width=device-width, initial-scale=1.0">

    <title>{} - Nova Dashboard</title>

    <style>
        body {{
            margin: 0;
            padding: 60px 20px;
            background: #0f172a;
            color: white;
            font-family: Arial, sans-serif;
        }}

        .box {{
            max-width: 650px;
            margin: auto;
            background: #1e293b;
            padding: 40px;
            border-radius: 18px;
            text-align: center;
            border: 1px solid #334155;
        }}

        h1 {{
            margin-top: 0;
        }}

        .error {{
            margin: 25px 0;
            padding: 18px;
            background: #3f1d1d;
            border: 1px solid #ef4444;
            border-radius: 10px;
            color: #fecaca;
        }}

        a {{
            display: inline-block;
            margin-top: 10px;
            padding: 12px 20px;
            background: #2563eb;
            color: white;
            text-decoration: none;
            border-radius: 8px;
        }}

        a:hover {{
            background: #1d4ed8;
        }}
    </style>
</head>

<body>

    <div class="box">

        <h1>❌ {}</h1>

        <div class="error">
            {}
        </div>

        <a href="/login">
            Try Discord Login Again
        </a>

        <br>

        <a href="/">
            Back to Home
        </a>

    </div>

</body>
</html>"##,
        title,
        title,
        message
    ))
    .into_response()
}