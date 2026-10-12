use axum::{
    extract::{Path, State},
    http::HeaderMap,
    response::{Html, IntoResponse, Redirect, Response},
};

use crate::dashboard::{
    helpers::{
        bot_is_in_guild,
        get_session,
        get_user_guild,
        html_escape,
    },
    state::DashboardState,
};

pub async fn page(
    State(state): State<DashboardState>,
    headers: HeaderMap,
    Path(guild_id): Path<String>,
) -> Response {
    let session = match get_session(&headers, &state) {
        Some(session) => session,
        None => return Redirect::to("/login").into_response(),
    };

    let guild = match get_user_guild(&session, &guild_id) {
        Some(guild) => guild,
        None => {
            return Html(
                r##"<!DOCTYPE html>
<html lang="en">
<head>
<meta charset="UTF-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<meta name="theme-color" content="#111318">
<title>Access Denied - NovaBot Dashboard</title>
<style>
*{box-sizing:border-box}
body{margin:0;min-height:100vh;display:grid;place-items:center;padding:24px;
background:#111318;color:#f5f6fb;font-family:Segoe UI,Arial,sans-serif}
.panel{width:min(560px,100%);padding:36px;background:#191b23;
border:1px solid #2d303b;border-radius:18px;text-align:center}
.icon{font-size:42px}
h1{font-size:27px}
p{color:#a1a6b8;line-height:1.7}
a{display:inline-block;margin-top:12px;padding:12px 18px;
background:#5865f2;border-radius:9px;color:white;text-decoration:none;font-weight:700}
a:hover{background:#4752c4}
</style>
</head>
<body>
<main class="panel">
<div class="icon">&#128683;</div>
<h1>Access denied</h1>
<p>You must own this Discord server or have Administrator permission to manage it.</p>
<a href="/dashboard">Back to NovaBot Dashboard</a>
</main>
</body>
</html>"##
                    .to_string(),
            )
            .into_response();
        }
    };

    if !bot_is_in_guild(&state, &guild_id).await {
        let guild_name = html_escape(&guild.name);
        let permission = if guild.owner {
            "Server Owner"
        } else {
            "Administrator"
        };

        let html = format!(
            r##"<!DOCTYPE html>
<html lang="en">
<head>
<meta charset="UTF-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<meta name="theme-color" content="#111318">
<title>{guild_name} - NovaBot Dashboard</title>
<style>
*{{box-sizing:border-box}}
body{{margin:0;min-height:100vh;display:grid;place-items:center;padding:24px;
background:radial-gradient(ellipse at 50% -20%,#29316b 0%,transparent 55%),#111318;
color:#f5f6fb;font-family:Segoe UI,Arial,sans-serif}}
.panel{{width:min(620px,100%);padding:36px;background:#191b23;
border:1px solid #2d303b;border-radius:18px}}
.brand{{font-weight:800;font-size:20px;margin-bottom:28px}}
.icon{{font-size:43px}}
h1{{font-size:28px;margin-bottom:10px}}
p{{color:#a1a6b8;line-height:1.7}}
.warning{{margin:24px 0;padding:20px;background:#e6a23c12;
border:1px solid #e6a23c55;border-radius:12px}}
.warning h2{{font-size:18px;margin-top:0;color:#f2c36b}}
.button{{display:inline-block;margin:8px 8px 0 0;padding:12px 16px;
border-radius:9px;background:#5865f2;color:white;text-decoration:none;font-weight:700}}
.button:hover{{background:#4752c4}}
.secondary{{background:#252837;border:1px solid #3a3e4b}}
.secondary:hover{{background:#343746}}
</style>
</head>
<body>
<main class="panel">
<div class="brand">&#129302; NovaBot Dashboard</div>
<div class="icon">&#128274;</div>
<h1>{guild_name}</h1>
<div class="warning">
<h2>NovaBot isn't installed</h2>
<p>Invite NovaBot to this server before configuring its settings.</p>
</div>
<p>Your Discord access: <strong>{permission}</strong></p>
<a class="button" href="https://discord.com/oauth2/authorize?client_id={client_id}&permissions=8&scope=bot%20applications.commands&guild_id={guild_id}&disable_guild_select=true" target="_blank" rel="noopener noreferrer">Invite NovaBot</a>
<a class="button secondary" href="/dashboard">Back to servers</a>
</main>
</body>
</html>"##,
            guild_name = guild_name,
            permission = permission,
            client_id = state.client_id,
            guild_id = guild.id,
        );

        return Html(html).into_response();
    }

    let guild_name = html_escape(&guild.name);
    let guild_id_escaped = html_escape(&guild.id);
    let permission_text = if guild.owner {
        "Server Owner"
    } else {
        "Administrator"
    };

    let username = html_escape(
        session
            .user
            .global_name
            .as_deref()
            .unwrap_or(&session.user.username),
    );

    let html = format!(
        r##"<!DOCTYPE html>
<html lang="en">
<head>
<meta charset="UTF-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<meta name="theme-color" content="#111318">
<title>{guild_name} - NovaBot Dashboard</title>
<style>
*{{box-sizing:border-box}}
:root{{
--bg:#111318;--panel:#191b23;--hover:#20232e;--border:#2d303b;
--text:#f5f6fb;--muted:#a1a6b8;--accent:#5865f2;--accent-hover:#4752c4
}}
body{{margin:0;min-height:100vh;background:
radial-gradient(ellipse at 50% -20%,#252c5c 0%,transparent 55%),var(--bg);
color:var(--text);font-family:Inter,"Segoe UI",Arial,sans-serif}}
a{{color:inherit}}
.header{{position:sticky;top:0;z-index:10;display:flex;align-items:center;
justify-content:space-between;gap:15px;padding:14px 5%;
background:#111318ed;border-bottom:1px solid var(--border);backdrop-filter:blur(16px)}}
.brand{{display:flex;align-items:center;gap:11px;text-decoration:none;font-weight:800}}
.brand-icon{{display:grid;place-items:center;width:41px;height:41px;border-radius:12px;
background:linear-gradient(135deg,#7380ff,#5865f2 65%,#7a50db);font-size:22px}}
.brand-name{{font-size:17px}}
.brand-subtitle{{margin-top:3px;font-size:11px;color:var(--muted);font-weight:400}}
.header-right{{display:flex;align-items:center;gap:14px}}
.user{{color:#d5d8e5;font-size:13px;max-width:180px;overflow:hidden;text-overflow:ellipsis;white-space:nowrap}}
.logout{{padding:9px 12px;border:1px solid var(--border);border-radius:9px;
text-decoration:none;font-size:12px;font-weight:700}}
.logout:hover{{background:var(--hover)}}
.layout{{display:grid;grid-template-columns:230px minmax(0,1fr);gap:26px;
width:min(1320px,94%);margin:30px auto 60px;align-items:start}}
.sidebar{{position:sticky;top:88px;padding:15px;background:#191b23e8;
border:1px solid var(--border);border-radius:15px}}
.server-mini{{display:flex;align-items:center;gap:11px;padding:8px 8px 17px;
border-bottom:1px solid var(--border);margin-bottom:14px;min-width:0}}
.server-mini-icon{{display:grid;place-items:center;flex-shrink:0;width:42px;height:42px;
border-radius:12px;background:linear-gradient(135deg,#626ff4,#8055ca);font-weight:800}}
.server-mini-name{{font-size:13px;font-weight:750;overflow-wrap:anywhere;line-height:1.4}}
.server-mini-label{{margin-top:4px;color:var(--muted);font-size:11px}}
.nav-label{{padding:5px 9px 9px;color:#82889c;font-size:10px;font-weight:800;letter-spacing:1px}}
.nav-link{{display:flex;align-items:center;gap:10px;margin:3px 0;padding:11px 10px;
border-radius:9px;color:#b6bbcc;text-decoration:none;font-size:12px;font-weight:650;
transition:background .15s,color .15s}}
.nav-link:hover{{background:var(--hover);color:white}}
.nav-link.active{{background:#5865f228;color:#c4c9ff}}
.nav-icon{{width:19px;text-align:center;font-size:15px}}
.sidebar-bottom{{border-top:1px solid var(--border);margin-top:15px;padding-top:13px}}
.main{{min-width:0}}
.back{{display:inline-block;margin-bottom:20px;color:#b7bdff;text-decoration:none;font-size:12px;font-weight:650}}
.back:hover{{color:white}}
.eyebrow{{display:inline-flex;align-items:center;gap:8px;padding:7px 10px;
border:1px solid #5865f244;border-radius:999px;background:#5865f218;color:#b7bdff;
font-size:10px;font-weight:800;letter-spacing:.6px}}
.dot{{width:7px;height:7px;border-radius:50%;background:#67d995;box-shadow:0 0 8px #67d99566}}
h1{{margin:17px 0 9px;font-size:clamp(28px,4vw,39px);letter-spacing:-1px;overflow-wrap:anywhere}}
.subtitle{{margin:0;color:var(--muted);font-size:14px;line-height:1.7}}
.server-hero{{padding:26px;margin-bottom:22px;border:1px solid var(--border);
border-radius:16px;background:linear-gradient(145deg,#1e2231,#191b23 75%)}}
.hero-top{{display:flex;align-items:center;justify-content:space-between;gap:16px;flex-wrap:wrap}}
.permission{{display:inline-block;margin-top:14px;padding:7px 10px;border-radius:8px;
background:#5865f21c;color:#b7bdff;font-size:11px;font-weight:700}}
.connected{{display:inline-flex;align-items:center;gap:8px;padding:8px 11px;
border-radius:8px;background:#3ba55c18;color:#67d995;font-size:11px;font-weight:750}}
.stats{{display:grid;grid-template-columns:repeat(3,minmax(0,1fr));gap:13px;margin-bottom:32px}}
.stat{{padding:17px;border:1px solid var(--border);border-radius:13px;background:var(--panel)}}
.stat-icon{{font-size:20px;margin-bottom:12px}}
.stat-label{{color:var(--muted);font-size:11px}}
.stat-value{{margin-top:6px;font-size:15px;font-weight:800;overflow-wrap:anywhere}}
.section-heading{{margin:0 0 16px}}
.section-heading h2{{margin:0;font-size:21px;letter-spacing:-.4px}}
.section-heading p{{margin:7px 0 0;color:var(--muted);font-size:12px;line-height:1.6}}
.grid{{display:grid;grid-template-columns:repeat(2,minmax(0,1fr));gap:15px}}
.card{{display:flex;flex-direction:column;min-width:0;padding:21px;border:1px solid var(--border);
border-radius:14px;background:linear-gradient(155deg,#1c1f29,#181a22);
transition:transform .16s,border-color .16s,background .16s}}
.card:hover{{transform:translateY(-2px);border-color:#5865f277;background:#20232e}}
.card-icon{{display:grid;place-items:center;width:43px;height:43px;margin-bottom:16px;
border-radius:12px;background:#5865f222;color:#b7bdff;font-size:21px}}
.card h3{{margin:0 0 8px;font-size:15px}}
.card p{{flex:1;margin:0 0 18px;color:#a1a6b8;font-size:12px;line-height:1.7}}
.button{{display:inline-flex;align-items:center;justify-content:center;gap:8px;align-self:flex-start;
padding:10px 13px;border-radius:8px;background:var(--accent);color:white;text-decoration:none;
font-size:11px;font-weight:750;transition:background .15s}}
.button:hover{{background:var(--accent-hover)}}
.coming{{display:inline-block;align-self:flex-start;padding:8px 10px;border-radius:8px;
background:#292b35;color:#9da3b6;font-size:10px;font-weight:750}}
.footer{{margin-top:30px;padding-top:20px;border-top:1px solid var(--border);
color:#81879b;font-size:11px;text-align:center}}
.footer a{{color:#b7bdff;text-decoration:none}}
@media(max-width:900px){{
.layout{{grid-template-columns:190px minmax(0,1fr);gap:17px}}
.stats{{grid-template-columns:1fr}}
}}
@media(max-width:650px){{
.header{{padding:12px 4%}}
.brand-name{{font-size:14px}}
.brand-subtitle{{display:none}}
.user{{max-width:95px;font-size:11px}}
.header-right{{gap:8px}}
.layout{{grid-template-columns:1fr;width:92%;margin-top:18px}}
.sidebar{{position:static;padding:10px}}
.server-mini{{padding-bottom:10px;margin-bottom:8px}}
.nav-label{{padding-bottom:6px}}
.nav-list{{display:grid;grid-template-columns:repeat(2,minmax(0,1fr));gap:3px}}
.nav-link{{margin:0;padding:10px 8px;font-size:11px}}
.sidebar-bottom{{margin-top:9px;padding-top:8px}}
.server-hero{{padding:20px}}
.stats{{grid-template-columns:repeat(3,minmax(0,1fr));gap:8px}}
.stat{{padding:12px 9px}}
.stat-icon{{font-size:17px;margin-bottom:8px}}
.stat-value{{font-size:12px}}
.stat-label{{font-size:10px}}
.grid{{grid-template-columns:1fr}}
}}
@media(prefers-reduced-motion:reduce){{
*,*::before,*::after{{transition:none!important;scroll-behavior:auto!important}}
}}
</style>
</head>
<body>
<header class="header">
<a class="brand" href="/dashboard">
<span class="brand-icon">&#129302;</span>
<span>
<span class="brand-name">NovaBot Dashboard</span>
<span class="brand-subtitle">Your Discord server control centre</span>
</span>
</a>
<div class="header-right">
<span class="user">{username}</span>
<a class="logout" href="/logout">Log out</a>
</div>
</header>

<div class="layout">
<aside class="sidebar">
<div class="server-mini">
<div class="server-mini-icon">{initial}</div>
<div style="min-width:0">
<div class="server-mini-name">{guild_name}</div>
<div class="server-mini-label">Server management</div>
</div>
</div>

<div class="nav-label">SERVER MENU</div>
<nav class="nav-list" aria-label="Server configuration">
<a class="nav-link active" href="/server/{guild_id}"><span class="nav-icon">&#9635;</span> Overview</a>
<a class="nav-link" href="/server/{guild_id}/settings"><span class="nav-icon">&#9881;</span> Settings</a>
<a class="nav-link" href="/server/{guild_id}/moderation"><span class="nav-icon">&#128737;</span> Moderation</a>
<a class="nav-link" href="/server/{guild_id}/welcome"><span class="nav-icon">&#128075;</span> Welcome</a>
<a class="nav-link" href="/server/{guild_id}/verification"><span class="nav-icon">&#10003;</span> Verification</a>
<a class="nav-link" href="/server/{guild_id}/commands"><span class="nav-icon">&#9000;</span> Commands</a>
<a class="nav-link" href="/server/{guild_id}/notifications"><span class="nav-icon">&#128246;</span> Notifications</a>
<a class="nav-link" href="/server/{guild_id}/economy"><span class="nav-icon">&#128176;</span> Economy</a>
<a class="nav-link" href="/server/{guild_id}/security"><span class="nav-icon">&#128737;</span> Security</a>
</nav>

<div class="sidebar-bottom">
<div class="nav-label">NAVIGATION</div>
<a class="nav-link" href="/dashboard"><span class="nav-icon">&#8592;</span> All servers</a>
<a class="nav-link" href="/logout"><span class="nav-icon">&#10162;</span> Log out</a>
</div>
</aside>

<main class="main">
<a class="back" href="/dashboard">&#8592; Back to all servers</a>

<section class="server-hero">
<div class="hero-top">
<div>
<span class="eyebrow"><span class="dot"></span> SERVER OVERVIEW</span>
<h1>{guild_name}</h1>
<p class="subtitle">Manage NovaBot's features and settings for this Discord server.</p>
<span class="permission">&#10003; {permission_text}</span>
</div>
<span class="connected"><span class="dot"></span> NovaBot installed</span>
</div>
</section>

<section class="stats" aria-label="Server status">
<div class="stat">
<div class="stat-icon">&#129302;</div>
<div class="stat-label">Bot status</div>
<div class="stat-value" style="color:#67d995">Connected</div>
</div>
<div class="stat">
<div class="stat-icon">&#128274;</div>
<div class="stat-label">Your access</div>
<div class="stat-value">{permission_text}</div>
</div>
<div class="stat">
<div class="stat-icon">&#9881;</div>
<div class="stat-label">Configuration</div>
<div class="stat-value">Available</div>
</div>
</section>

<section>
<div class="section-heading">
<h2>Configuration</h2>
<p>Choose a category to customise how NovaBot works in this server.</p>
</div>

<div class="grid">
<article class="card">
<div class="card-icon">&#9881;</div>
<h3>Server Settings</h3>
<p>Change the command prefix and configure general NovaBot behaviour.</p>
<a class="button" href="/server/{guild_id}/settings">Manage settings <span>&#8594;</span></a>
</article>

<article class="card">
<div class="card-icon">&#128737;</div>
<h3>Moderation</h3>
<p>Configure warnings, moderation features and action logging.</p>
<a class="button" href="/server/{guild_id}/moderation">Configure moderation <span>&#8594;</span></a>
</article>

<article class="card">
<div class="card-icon">&#128075;</div>
<h3>Welcome System</h3>
<p>Customise welcome messages and choose where new members are greeted.</p>
<a class="button" href="/server/{guild_id}/welcome">Configure welcome <span>&#8594;</span></a>
</article>

<article class="card">
<div class="card-icon">&#9989;</div>
<h3>Verification</h3>
<p>Set up member verification, the verification channel and role.</p>
<a class="button" href="/server/{guild_id}/verification">Configure verification <span>&#8594;</span></a>
</article>

<article class="card">
<div class="card-icon">&#9000;</div>
<h3>Commands</h3>
<p>Control which supported NovaBot commands are enabled for this server.</p>
<a class="button" href="/server/{guild_id}/commands">Manage commands <span>&#8594;</span></a>
</article>

<article class="card">
<div class="card-icon">&#128246;</div>
<h3>Notifications</h3>
<p>Configure Twitch and YouTube notifications for stream and video alerts.</p>
<a class="button" href="/server/{guild_id}/notifications">Manage notifications <span>&#8594;</span></a>
</article>

<article class="card">
<div class="card-icon">&#128737;</div>
<h3>Security</h3>
<p>Configure anti-raid, anti-spam, anti-nuke, scam detection, and content filtering.</p>
<a class="button" href="/server/{guild_id}/security">Manage security <span>&#8594;</span></a>
</article>

<article class="card">
<div class="card-icon">&#128176;</div>
<h3>Economy</h3>
<p>Manage server currency, balances and shop features when this module is available.</p>
<span class="coming">COMING SOON</span>
</article>

<article class="card">
<div class="card-icon">&#127925;</div>
<h3>Music</h3>
<p>Future controls for music playback and voice-channel features.</p>
<span class="coming">COMING SOON</span>
</article>

<article class="card">
<div class="card-icon">&#128101;</div>
<h3>Permissions</h3>
<p>Future controls for custom ranks and access to bot commands.</p>
<span class="coming">COMING SOON</span>
</article>
</div>
</section>

<footer class="footer">
<p>Powered by <strong>NovaBot</strong> · <a href="https://github.com/sootypage/novabot" target="_blank" rel="noopener noreferrer">GitHub</a></p>
</footer>
</main>
</div>
</body>
</html>"##,
        guild_name = guild_name,
        guild_id = guild_id_escaped,
        permission_text = permission_text,
        username = username,
        initial = html_escape(
            &guild.name.chars().next().unwrap_or('?').to_uppercase().collect::<String>()
        ),
    );

    Html(html).into_response()
}