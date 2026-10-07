use axum::{
    http::HeaderMap,
    response::{Html, IntoResponse},
    extract::State,
};

use crate::dashboard::{
    helpers::get_session,
    state::DashboardState,
};

pub async fn page(
    headers: HeaderMap,
    State(state): State<DashboardState>,
) -> impl IntoResponse {
    if get_session(&headers, &state).is_some() {
        return Html(
            r##"
            <html>
            <head>
                <meta charset="UTF-8">
                <title>Nova Dashboard</title>

                <style>
                    body {
                        margin: 0;
                        background: #0b0f19;
                        color: white;
                        font-family: Arial, sans-serif;
                        text-align: center;
                    }

                    .container {
                        max-width: 900px;
                        margin: 100px auto;
                        padding: 30px;
                    }

                    h1 {
                        font-size: 65px;
                        margin-bottom: 20px;
                    }

                    .gradient {
                        background:
                            linear-gradient(
                                90deg,
                                #7289da,
                                #9b87f5,
                                #d946ef
                            );

                        -webkit-background-clip: text;
                        background-clip: text;
                        color: transparent;
                    }

                    p {
                        color: #9ca3af;
                        font-size: 19px;
                        line-height: 1.7;
                    }

                    a {
                        display: inline-block;
                        margin-top: 25px;
                        padding: 14px 25px;
                        background: #5865f2;
                        color: white;
                        text-decoration: none;
                        border-radius: 9px;
                    }

                    a:hover {
                        background: #4752c4;
                    }
                </style>
            </head>

            <body>

                <div class="container">

                    <h1>
                        Nova
                        <span class="gradient">
                            Dashboard
                        </span>
                    </h1>

                    <p>
                        Manage your Discord servers,
                        moderation, welcome system,
                        economy, music, permissions,
                        and more.
                    </p>

                    <a href="/dashboard">
                        Open Dashboard
                    </a>

                </div>

            </body>
            </html>
            "##
            .to_string(),
        )
        .into_response();
    }

    Html(
        r##"
        <html>
        <head>
            <meta charset="UTF-8">
            <title>Nova Dashboard</title>

            <style>
                body {
                    margin: 0;
                    background: #0b0f19;
                    color: white;
                    font-family: Arial, sans-serif;
                    text-align: center;
                }

                .container {
                    max-width: 900px;
                    margin: 100px auto;
                    padding: 30px;
                }

                h1 {
                    font-size: 65px;
                }

                .gradient {
                    background:
                        linear-gradient(
                            90deg,
                            #7289da,
                            #9b87f5,
                            #d946ef
                        );

                    -webkit-background-clip: text;
                    background-clip: text;
                    color: transparent;
                }

                p {
                    color: #9ca3af;
                    font-size: 19px;
                    line-height: 1.7;
                }

                a {
                    display: inline-block;
                    margin-top: 25px;
                    padding: 14px 25px;
                    background: #5865f2;
                    color: white;
                    text-decoration: none;
                    border-radius: 9px;
                }

                a:hover {
                    background: #4752c4;
                }
            </style>
        </head>

        <body>

            <div class="container">

                <h1>
                    Nova
                    <span class="gradient">
                        Dashboard
                    </span>
                </h1>

                <p>
                    Manage your Discord servers
                    from one powerful dashboard.
                </p>

                <a href="/login">
                    Login with Discord
                </a>

            </div>

        </body>
        </html>
        "##
        .to_string(),
    )
    .into_response()
}