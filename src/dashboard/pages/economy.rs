use axum::{
    extract::{Path, State},
    http::HeaderMap,
    response::{Html, IntoResponse, Redirect, Response},
};

use crate::{
    dashboard::{
        helpers::{bot_is_in_guild, get_session, get_user_guild},
        state::DashboardState,
    },
};

pub async fn page(
    State(state): State<DashboardState>,
    Path(guild_id): Path<String>,
    headers: HeaderMap,
) -> Response {
    let session = match get_session(&headers, &state) {
        Some(session) => session,
        None => return Redirect::to("/login").into_response(),
    };

    if get_user_guild(&session, &guild_id).is_none() {
        return Html(
            "<h1>❌ You don't have permission to manage this server.</h1>",
        )
        .into_response();
    }

    if !bot_is_in_guild(&state, &guild_id).await {
        return Html("<h1>❌ NovaBot is not installed.</h1>").into_response();
    }

    let _id = match guild_id.parse::<u64>() {
        Ok(id) => id,
        Err(_) => {
            return Html("<h1>❌ Invalid server ID.</h1>").into_response();
        }
    };

    let html = format!(
        r#"
<!DOCTYPE html>
<html lang="en">
<head>
    <meta charset="UTF-8">
    <meta name="viewport" content="width=device-width, initial-scale=1.0">
    <title>Economy - NovaBot</title>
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
        .container {{
            max-width: 950px;
            margin: 40px auto;
            padding: 20px;
        }}
        .card {{
            background: #1e293b;
            border: 1px solid #334155;
            border-radius: 16px;
            padding: 28px;
            margin-bottom: 20px;
        }}
        .stats {{
            display: grid;
            grid-template-columns: repeat(auto-fit, minmax(200px, 1fr));
            gap: 20px;
            margin-bottom: 20px;
        }}
        .stat {{
            background: #111827;
            padding: 20px;
            border-radius: 12px;
            text-align: center;
        }}
        .stat-value {{
            font-size: 32px;
            font-weight: bold;
            color: #60a5fa;
        }}
        .stat-label {{
            color: #9ca3af;
            margin-top: 8px;
        }}
        .commands {{
            display: grid;
            grid-template-columns: repeat(auto-fit, minmax(250px, 1fr));
            gap: 15px;
        }}
        .command {{
            background: #111827;
            padding: 15px;
            border-radius: 8px;
            border-left: 4px solid #60a5fa;
        }}
        .command-name {{
            font-weight: bold;
            margin-bottom: 5px;
        }}
        .command-desc {{
            color: #9ca3af;
            font-size: 14px;
        }}
        a {{
            color: #93c5fd;
            text-decoration: none;
        }}
        a:hover {{
            text-decoration: underline;
        }}
        h1 {{
            margin-bottom: 10px;
        }}
        .description {{
            color: #cbd5e1;
            margin-bottom: 20px;
        }}
    </style>
</head>
<body>
<div class="container">
<div class="card">
    <a href="/server/{}">← Back to Server</a>
    <h1>💰 Economy System</h1>
    <p class="description">
        Manage your server's economy system and view available commands.
    </p>

    <div class="stats">
        <div class="stat">
            <div class="stat-value">0</div>
            <div class="stat-label">Total Users</div>
        </div>
        <div class="stat">
            <div class="stat-value">$0</div>
            <div class="stat-label">Total Money in Circulation</div>
        </div>
        <div class="stat">
            <div class="stat-value">0</div>
            <div class="stat-label">Active Economy Users</div>
        </div>
    </div>

    <h2>Available Commands</h2>
    <div class="commands">
        <div class="command">
            <div class="command-name">!balance / !bal</div>
            <div class="command-desc">Check your wallet and bank balance</div>
        </div>
        <div class="command">
            <div class="command-name">!daily</div>
            <div class="command-desc">Claim your daily reward ($1000)</div>
        </div>
        <div class="command">
            <div class="command-name">!work</div>
            <div class="command-desc">Work to earn coins (50-200)</div>
        </div>
        <div class="command">
            <div class="command-name">!pay @user</div>
            <div class="command-desc">Send money to another user</div>
        </div>
        <div class="command">
            <div class="command-name">!give @user</div>
            <div class="command-desc">Give coins to another user</div>
        </div>
        <div class="command">
            <div class="command-name">!deposit [amount|all]</div>
            <div class="command-desc">Deposit money to bank</div>
        </div>
        <div class="command">
            <div class="command-name">!withdraw [amount|all]</div>
            <div class="command-desc">Withdraw money from bank</div>
        </div>
        <div class="command">
            <div class="command-name">!gamble [amount]</div>
            <div class="command-desc">Gamble your coins (50% win rate)</div>
        </div>
        <div class="command">
            <div class="command-name">!steal @user</div>
            <div class="command-desc">Try to steal from another user (30% success)</div>
        </div>
        <div class="command">
            <div class="command-name">!leaderboard</div>
            <div class="command-desc">View the richest users</div>
        </div>
    </div>
</div>
</div>
</body>
</html>
"#,
        guild_id
    );

    Html(html).into_response()
}
