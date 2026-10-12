use axum::{
    extract::State,
    http::HeaderMap,
    response::{Html, IntoResponse},
};

use crate::dashboard::{
    helpers::get_session,
    state::DashboardState,
};

const STYLES: &str = r#"
* {
    box-sizing: border-box;
}

:root {
    color-scheme: dark;
    --bg: #080b14;
    --panel: #101625;
    --border: #222c42;
    --muted: #a1aec8;
    --purple: #6965ff;
    --blue: #408cff;
}

html {
    scroll-behavior: smooth;
}

body {
    margin: 0;
    background: var(--bg);
    color: #f7f8ff;
    font-family: Inter, system-ui, -apple-system, BlinkMacSystemFont,
        "Segoe UI", sans-serif;
}

a {
    color: inherit;
    text-decoration: none;
}

.wrap {
    width: min(1160px, calc(100% - 40px));
    margin: auto;
}

nav {
    min-height: 76px;
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 20px;
    border-bottom: 1px solid rgba(255,255,255,.07);
}

.brand {
    display: flex;
    align-items: center;
    gap: 12px;
    font-weight: 800;
    font-size: 21px;
}

.logo {
    width: 42px;
    height: 42px;
    display: grid;
    place-items: center;
    border-radius: 14px;
    background: linear-gradient(135deg, #7867ff, #368cff);
    box-shadow: 0 0 30px #655bff35;
    font-size: 24px;
}

.brand small {
    display: block;
    color: var(--muted);
    font-size: 11px;
    font-weight: 500;
}

.navlinks {
    display: flex;
    align-items: center;
    gap: 24px;
    color: #c2cbe0;
    font-size: 14px;
}

.navlinks a:hover,
footer a:hover {
    color: white;
}

.btn {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    gap: 9px;
    padding: 13px 19px;
    border-radius: 10px;
    font-weight: 700;
    font-size: 14px;
    background: linear-gradient(110deg, #6258f5, #397ef5);
    color: white;
    border: 1px solid #8582ff40;
    box-shadow: 0 8px 26px #514cff25;
    transition: transform .2s, filter .2s;
}

.btn:hover {
    transform: translateY(-2px);
    filter: brightness(1.12);
}

.btn.secondary {
    background: #151d30;
    box-shadow: none;
    border-color: var(--border);
}

.hero {
    position: relative;
    overflow: hidden;
    margin-top: 38px;
    padding: 70px 58px;
    border: 1px solid #303b67;
    border-radius: 25px;
    background:
        radial-gradient(ellipse at 90% 10%, #3937a94d, transparent 40%),
        radial-gradient(ellipse at 70% 100%, #174e9a44, transparent 40%),
        linear-gradient(120deg, #111a38, #101425 65%, #14182d);
}

.hero-content {
    position: relative;
    z-index: 1;
    max-width: 700px;
}

.eyebrow {
    color: #a6a1ff;
    font-size: 12px;
    font-weight: 800;
    letter-spacing: 2px;
    text-transform: uppercase;
}

h1 {
    margin: 18px 0;
    font-size: clamp(38px, 5.5vw, 64px);
    line-height: 1.08;
    letter-spacing: -2.2px;
}

.gradient {
    background: linear-gradient(90deg, #8c83ff, #5ba8ff);
    -webkit-background-clip: text;
    background-clip: text;
    color: transparent;
}

.lead {
    color: #b9c4dd;
    font-size: 17px;
    line-height: 1.85;
    max-width: 610px;
}

.actions {
    display: flex;
    flex-wrap: wrap;
    gap: 12px;
    margin-top: 27px;
}

.hero-note {
    margin-top: 22px;
    color: #94a3bd;
    font-size: 12px;
}

.section {
    padding-top: 76px;
}

.section-head {
    display: flex;
    align-items: end;
    justify-content: space-between;
    gap: 20px;
    margin-bottom: 25px;
}

h2 {
    margin: 0;
    font-size: 29px;
    letter-spacing: -.7px;
}

.sub {
    margin-top: 10px;
    color: var(--muted);
    line-height: 1.7;
    font-size: 14px;
}

.grid {
    display: grid;
    grid-template-columns: repeat(3, minmax(0, 1fr));
    gap: 17px;
}

.card {
    padding: 24px;
    border: 1px solid var(--border);
    border-radius: 16px;
    background: linear-gradient(145deg, #121a2b, #0e1421);
    transition: transform .2s, border-color .2s;
}

.card:hover {
    transform: translateY(-3px);
    border-color: #5f67b8;
}

.icon {
    width: 46px;
    height: 46px;
    display: grid;
    place-items: center;
    border-radius: 13px;
    background: #5146dc2c;
    font-size: 23px;
    margin-bottom: 19px;
}

.card h3 {
    margin: 0 0 10px;
    font-size: 17px;
}

.card p {
    margin: 0;
    color: var(--muted);
    font-size: 13px;
    line-height: 1.8;
}

.tag {
    display: inline-block;
    margin-top: 17px;
    padding: 5px 9px;
    border: 1px solid #5f65b64d;
    background: #5155a51c;
    border-radius: 30px;
    color: #aaa9ff;
    font-size: 11px;
}

.split {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 18px;
}

.panel {
    border: 1px solid var(--border);
    border-radius: 18px;
    padding: 29px;
    background: #101625;
}

.checklist {
    list-style: none;
    margin: 20px 0 0;
    padding: 0;
}

.checklist li {
    display: flex;
    gap: 12px;
    margin: 15px 0;
    color: #c2cbe0;
    font-size: 14px;
    line-height: 1.6;
}

.check {
    color: #70e0b1;
    font-weight: 900;
}

.steps {
    display: grid;
    grid-template-columns: repeat(3, minmax(0, 1fr));
    gap: 17px;
}

.step {
    padding: 22px;
    border-radius: 15px;
    background: #0e1421;
    border: 1px solid var(--border);
}

.stepnum {
    color: #9c96ff;
    font-size: 12px;
    font-weight: 800;
    letter-spacing: 1px;
}

.step h3 {
    font-size: 16px;
    margin: 12px 0 8px;
}

.step p {
    font-size: 13px;
    line-height: 1.7;
    color: var(--muted);
    margin: 0;
}

.cta {
    margin-top: 76px;
    padding: 42px;
    border-radius: 21px;
    border: 1px solid #3b4280;
    background:
        radial-gradient(ellipse at 100% 0%, #5144ad40, transparent 55%),
        #111832;
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 25px;
}

.cta h2 {
    font-size: 27px;
}

.cta p {
    color: #b8c4df;
    line-height: 1.7;
    font-size: 14px;
}

.status {
    display: inline-flex;
    align-items: center;
    gap: 8px;
    color: #91e8bd;
    font-size: 12px;
}

.dot {
    width: 8px;
    height: 8px;
    border-radius: 50%;
    background: #4ce0a0;
    box-shadow: 0 0 10px #4ce0a055;
}

.dashboard-box {
    margin-top: 35px;
    padding: 28px;
    background: #101625;
    border: 1px solid var(--border);
    border-radius: 18px;
}

footer {
    display: flex;
    justify-content: space-between;
    align-items: center;
    gap: 20px;
    padding: 28px 0;
    margin-top: 50px;
    border-top: 1px solid rgba(255,255,255,.08);
    color: #8794ae;
    font-size: 12px;
}

.footerlinks {
    display: flex;
    flex-wrap: wrap;
    gap: 18px;
}

@media (max-width: 760px) {
    .navlinks {
        gap: 12px;
    }

    .navlinks .optional {
        display: none;
    }

    .hero {
        padding: 43px 25px;
        margin-top: 22px;
    }

    .grid {
        grid-template-columns: repeat(2, minmax(0, 1fr));
    }

    .split {
        grid-template-columns: 1fr;
    }

    .steps {
        grid-template-columns: 1fr;
    }

    .section {
        padding-top: 55px;
    }

    .cta {
        padding: 28px;
        align-items: flex-start;
        flex-direction: column;
    }
}

@media (max-width: 480px) {
    .wrap {
        width: calc(100% - 28px);
    }

    .brand {
        font-size: 18px;
    }

    .logo {
        width: 38px;
        height: 38px;
    }

    .navlinks {
        gap: 9px;
        font-size: 12px;
    }

    .grid {
        grid-template-columns: 1fr;
    }

    h1 {
        letter-spacing: -1.3px;
    }

    .lead {
        font-size: 15px;
    }

    .section-head {
        align-items: flex-start;
        flex-direction: column;
    }

    footer {
        flex-direction: column;
        align-items: flex-start;
    }
}
"#;

fn page_shell(title: &str, body: &str) -> String {
    format!(
        r##"<!DOCTYPE html>
<html lang="en">
<head>
<meta charset="UTF-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<meta name="theme-color" content="#080b14">
<meta name="description" content="NovaBot helps you manage, moderate and grow your Discord community.">
<title>{}</title>
<style>{}</style>
</head>
<body>
<div class="wrap">
{}
</div>
</body>
</html>"##,
        title, STYLES, body
    )
}

pub async fn page(
    headers: HeaderMap,
    State(state): State<DashboardState>,
) -> impl IntoResponse {
    if get_session(&headers, &state).is_some() {
        let body = r##"
<header>
<nav>
<a class="brand" href="/"><span class="logo">🤖</span><span>NovaBot<small>Discord Bot Dashboard</small></span></a>
<div class="navlinks">
<a href="/">Website</a>
<a href="/dashboard">Dashboard</a>
<a class="btn secondary" href="/logout">Log out</a>
</div>
</nav>
</header>
<main>
<section class="hero">
<div class="hero-content">
<div class="eyebrow">Welcome back to NovaBot</div>
<h1>Your Discord server.<br><span class="gradient">Under control.</span></h1>
<p class="lead">Your community tools, gathered in one place. Open your dashboard to manage server settings, welcome messages, verification, moderation and commands.</p>
<div class="actions">
<a class="btn" href="/dashboard">▦ &nbsp; Open Dashboard →</a>
<a class="btn secondary" href="#features">Explore Features</a>
</div>
</div>
</section>
<section class="dashboard-box">
<div class="status"><span class="dot"></span> You are logged in</div>
<h2 style="margin-top:16px">Ready to manage your community?</h2>
<p class="sub">Choose a server from your dashboard to access its available configuration pages. You need to own the server or have Administrator permission to manage it.</p>
<div class="actions"><a class="btn" href="/dashboard">Go to My Servers →</a></div>
</section>
<section class="section" id="features">
<div class="section-head"><div><h2>Your tools, one dashboard</h2><p class="sub">Quick access to NovaBot's server management features.</p></div></div>
<div class="grid">
<div class="card"><div class="icon">🛡️</div><h3>Moderation</h3><p>Manage moderation settings, warnings and logging for your community.</p></div>
<div class="card"><div class="icon">👋</div><h3>Welcome Messages</h3><p>Configure welcome channels and personalize messages for new members.</p></div>
<div class="card"><div class="icon">✅</div><h3>Verification</h3><p>Configure verification messages, channels and roles for your server.</p></div>
<div class="card"><div class="icon">⚙️</div><h3>Command Controls</h3><p>Enable or disable supported commands for each server.</p></div>
<div class="card"><div class="icon">🎵</div><h3>Music</h3><p>Use NovaBot's music commands in servers where the bot is configured.</p></div>
<div class="card"><div class="icon">🚀</div><h3>More on the way</h3><p>NovaBot's dashboard can grow with new tools and integrations over time.</p></div>
</div>
</section>
</main>
<footer>
<a class="brand" href="/"><span class="logo">🤖</span><span>NovaBot<small>Discord Bot Dashboard</small></span></a>
<div class="footerlinks"><a href="/dashboard">Dashboard</a><a href="https://github.com/sootypage/novabot">GitHub</a></div>
<span>Built for Discord communities.</span>
</footer>
"##;

        return Html(page_shell("NovaBot | Dashboard", body)).into_response();
    }

    let body = r##"
<header>
<nav>
<a class="brand" href="/"><span class="logo">🤖</span><span>NovaBot<small>Discord Bot &amp; Community Tools</small></span></a>
<div class="navlinks">
<a class="optional" href="#features">Features</a>
<a class="optional" href="#how-it-works">How It Works</a>
<a class="optional" href="https://github.com/sootypage/novabot">GitHub</a>
<a class="btn" href="/login">Login with Discord →</a>
</div>
</nav>
</header>
<main>
<section class="hero">
<div class="hero-content">
<div class="eyebrow">A better way to manage your community</div>
<h1>Make your Discord<br><span class="gradient">community thrive.</span></h1>
<p class="lead">Meet NovaBot — your toolkit for managing and protecting your Discord server. Configure moderation, welcome messages, verification and more through one convenient dashboard.</p>
<div class="actions">
<a class="btn" href="/login">☁ &nbsp; Login with Discord</a>
<a class="btn secondary" href="#features">Explore Features ↓</a>
</div>
<div class="hero-note">Simple server management · Useful community tools · More features planned</div>
</div>
</section>

<section class="section" id="features">
<div class="section-head">
<div><h2>Everything your community needs</h2><p class="sub">Manage the tools that help keep your Discord server welcoming, organized and safe.</p></div>
</div>
<div class="grid">
<div class="card"><div class="icon">🛡️</div><h3>Moderation Tools</h3><p>Use moderation commands and configure warning and moderation-log settings for your server.</p><span class="tag">Server management</span></div>
<div class="card"><div class="icon">👋</div><h3>Welcome System</h3><p>Welcome new members with custom messages and choose where those messages appear.</p><span class="tag">Custom messages</span></div>
<div class="card"><div class="icon">✅</div><h3>Member Verification</h3><p>Configure verification messages and roles to help organize your member onboarding.</p><span class="tag">Role-based setup</span></div>
<div class="card"><div class="icon">⚙️</div><h3>Command Controls</h3><p>Choose which supported NovaBot commands are enabled on your server.</p><span class="tag">Server-specific</span></div>
<div class="card"><div class="icon">🎵</div><h3>Music Commands</h3><p>Use music playback commands to listen with your community in voice channels.</p><span class="tag">Music tools</span></div>
<div class="card"><div class="icon">🧩</div><h3>Growing Feature Set</h3><p>NovaBot is designed to expand with more server tools and community features.</p><span class="tag">More planned</span></div>
</div>
</section>

<section class="section">
<div class="section-head"><div><h2>Built for server owners</h2><p class="sub">Get to the important settings without needing to remember every command.</p></div></div>
<div class="split">
<div class="panel">
<div class="icon">🎛️</div>
<h3>Manage each server individually</h3>
<p class="sub">Sign in with Discord and choose a server you own or administer. NovaBot keeps configuration separated by server.</p>
<ul class="checklist">
<li><span class="check">✓</span><span>Configure welcome messages and channels.</span></li>
<li><span class="check">✓</span><span>Set up verification roles and messages.</span></li>
<li><span class="check">✓</span><span>Adjust supported command availability.</span></li>
<li><span class="check">✓</span><span>Manage moderation and logging preferences.</span></li>
</ul>
</div>
<div class="panel">
<div class="icon">🔒</div>
<h3>Your server, your control</h3>
<p class="sub">The dashboard is designed around Discord authentication and server-level access.</p>
<ul class="checklist">
<li><span class="check">✓</span><span>Sign in using Discord OAuth.</span></li>
<li><span class="check">✓</span><span>Access servers where you have administrative permissions.</span></li>
<li><span class="check">✓</span><span>Configure settings through a web interface.</span></li>
<li><span class="check">✓</span><span>Return to your dashboard whenever you need to make a change.</span></li>
</ul>
</div>
</div>
</section>

<section class="section" id="how-it-works">
<div class="section-head"><div><h2>Get started in three steps</h2><p class="sub">Go from the public website to your server settings in just a few steps.</p></div></div>
<div class="steps">
<div class="step"><div class="stepnum">STEP 01</div><h3>Sign in with Discord</h3><p>Use your Discord account to authenticate and see the servers available to you.</p></div>
<div class="step"><div class="stepnum">STEP 02</div><h3>Choose your server</h3><p>Open a server where you have permission to manage settings. The bot must also be in that server for configuration.</p></div>
<div class="step"><div class="stepnum">STEP 03</div><h3>Configure NovaBot</h3><p>Open the available settings pages and customize NovaBot to suit your community.</p></div>
</div>
</section>

<section class="section">
<div class="section-head"><div><h2>More possibilities ahead</h2><p class="sub">The NovaBot feature set can continue to grow.</p></div></div>
<div class="grid">
<div class="card"><div class="icon">💰</div><h3>Economy</h3><p>Community currency and economy management are planned for a future update.</p><span class="tag">Coming Soon</span></div>
<div class="card"><div class="icon">🔑</div><h3>Advanced Permissions</h3><p>More detailed role and command permission controls are planned.</p><span class="tag">Coming Soon</span></div>
<div class="card"><div class="icon">📈</div><h3>Community Insights</h3><p>Additional statistics and community management tools may be added over time.</p><span class="tag">Planned</span></div>
</div>
</section>

<section class="cta">
<div><div class="eyebrow">Your community starts here</div><h2>Ready to meet NovaBot?</h2><p>Sign in with Discord and explore the server management tools available to you.</p></div>
<a class="btn" href="/login">Login with Discord →</a>
</section>
</main>
<footer>
<a class="brand" href="/"><span class="logo">🤖</span><span>NovaBot<small>Discord Bot &amp; Community Tools</small></span></a>
<div class="footerlinks"><a href="#features">Features</a><a href="#how-it-works">Getting Started</a><a href="https://github.com/sootypage/novabot">GitHub</a></div>
<span>Made for Discord communities.</span>
</footer>
"##;

    Html(page_shell("NovaBot | Discord Community Bot", body)).into_response()
}
