use axum::{
    response::{Html, IntoResponse},
};

pub async fn page() -> impl IntoResponse {
    Html(
        r##"
        <html>

        <head>

            <meta charset="UTF-8">

            <title>
                Login - Nova Dashboard
            </title>

            <style>

                body {
                    margin: 0;

                    background:
                        #0b0f19;

                    color: white;

                    font-family:
                        Arial,
                        sans-serif;

                    text-align:
                        center;
                }

                .container {
                    max-width:
                        600px;

                    margin:
                        120px auto;

                    padding:
                        30px;
                }

                a {
                    display:
                        inline-block;

                    padding:
                        14px 25px;

                    background:
                        #5865f2;

                    color:
                        white;

                    text-decoration:
                        none;

                    border-radius:
                        9px;
                }

                a:hover {
                    background:
                        #4752c4;
                }

            </style>

        </head>

        <body>

            <div class="container">

                <h1>
                    Login to Nova Dashboard
                </h1>

                <p>
                    Login with Discord to manage
                    your servers.
                </p>

                <a href="/login">
                    Continue with Discord
                </a>

            </div>

        </body>

        </html>
        "##
        .to_string(),
    )
}