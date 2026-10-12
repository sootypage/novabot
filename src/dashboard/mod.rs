use anyhow::{Context, Result};

use axum::{
    routing::{get, post},
    Router,
};

use std::env;

use tokio::net::TcpListener;

use state::DashboardState;

pub mod auth;
pub mod helpers;
pub mod pages;
pub mod state;

pub async fn start() -> Result<()> {
    let client_id =
        env::var("DISCORD_CLIENT_ID")
            .context("DISCORD_CLIENT_ID is not set")?;

    let client_secret =
        env::var("DISCORD_CLIENT_SECRET")
            .context("DISCORD_CLIENT_SECRET is not set")?;

    let redirect_uri =
        env::var("DASHBOARD_REDIRECT_URI")
            .context("DASHBOARD_REDIRECT_URI is not set")?;

    let bot_token =
        env::var("DISCORD_TOKEN")
            .context("DISCORD_TOKEN is not set")?;

    let host =
        env::var("DASHBOARD_HOST")
            .unwrap_or_else(|_| {
                "127.0.0.1".to_string()
            });

    let port =
        env::var("DASHBOARD_PORT")
            .unwrap_or_else(|_| {
                "40000".to_string()
            });

    let address = format!(
        "{}:{}",
        host,
        port
    );

    let state = DashboardState {
        client: reqwest::Client::new(),

        client_id,
        client_secret,
        redirect_uri,
        bot_token,

        sessions: std::sync::Arc::new(
            std::sync::RwLock::new(
                std::collections::HashMap::new()
            )
        ),

        oauth_states: std::sync::Arc::new(
            std::sync::RwLock::new(
                std::collections::HashMap::new()
            )
        ),
    };

    let app = Router::new()

        .route(
            "/",
            get(pages::home::page)
        )

        .route(
            "/login",
            get(auth::login)
        )

        .route(
            "/auth/callback",
            get(auth::oauth_callback)
        )

        .route(
            "/logout",
            get(auth::logout)
        )

        .route(
            "/dashboard",
            get(pages::dashboard::page)
        )

        .route(
            "/server/{guild_id}",
            get(pages::server::page)
        )

        .route(
            "/server/{guild_id}/settings",
            get(pages::settings::page)
                .post(pages::settings::save)
        )

        .route(
            "/server/{guild_id}/moderation",
            get(pages::moderation::page)
                .post(pages::moderation::save)
        )

        .route(
            "/server/{guild_id}/welcome",
            get(pages::welcome::page)
                .post(pages::welcome::save)
        )

        .route(
            "/server/{guild_id}/verification",
            get(pages::verification::page)
                .post(pages::verification::save)
        )

        .route(
            "/server/{guild_id}/commands",
            get(pages::commands::page)
                .post(pages::commands::save)
        )

        .route(
            "/server/{guild_id}/notifications",
            get(pages::notifications::page)
                .post(pages::notifications::save)
        )

        .route(
            "/server/{guild_id}/notifications/remove/twitch/{streamer_id}",
            get(pages::notifications::remove_twitch)
        )

        .route(
            "/server/{guild_id}/notifications/remove/youtube/{creator_id}",
            get(pages::notifications::remove_youtube)
        )

        .route(
            "/server/{guild_id}/security",
            get(pages::security::page)
                .post(pages::security::save)
        )

        .route(
            "/server/{guild_id}/security/blocklink",
            post(pages::security::block_link)
        )

        .route(
            "/server/{guild_id}/security/unblocklink/{link}",
            get(pages::security::unblock_link)
        )

        .route(
            "/server/{guild_id}/security/blockword",
            post(pages::security::block_word)
        )

        .route(
            "/server/{guild_id}/security/unblockword/{word}",
            get(pages::security::unblock_word)
        )

        .route(
            "/server/{guild_id}/economy",
            get(pages::economy::page)
        )

        .with_state(state);

    let listener =
        TcpListener::bind(&address)
            .await
            .with_context(|| {
                format!(
                    "Failed to start dashboard on {}",
                    address
                )
            })?;

    println!("=================================");
    println!("Dashboard started!");
    println!(
        "Dashboard URL: http://{}",
        address
    );
    println!("=================================");

    axum::serve(
        listener,
        app,
    )
    .await
    .context(
        "Dashboard server stopped"
    )?;

    Ok(())
}