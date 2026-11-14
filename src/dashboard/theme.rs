use axum::http::header;
use super::helpers::html_escape;

pub const STYLES: &str = include_str!("assets/dashboard.css");
pub const SCRIPT: &str = include_str!("assets/dashboard.js");

pub async fn stylesheet() -> impl axum::response::IntoResponse {
    ([(header::CONTENT_TYPE, "text/css; charset=utf-8"), (header::CACHE_CONTROL, "public, max-age=3600")], STYLES)
}
pub async fn javascript() -> impl axum::response::IntoResponse {
    ([(header::CONTENT_TYPE, "text/javascript; charset=utf-8"), (header::CACHE_CONTROL, "public, max-age=3600")], SCRIPT)
}

pub fn icon(name: &str) -> String {
    let path = match name {
        "servers" => "<rect x='3' y='3' width='7' height='7' rx='2'/><rect x='14' y='3' width='7' height='7' rx='2'/><rect x='3' y='14' width='7' height='7' rx='2'/><rect x='14' y='14' width='7' height='7' rx='2'/>",
        "overview" => "<path d='m3 10 9-7 9 7v10a1 1 0 0 1-1 1h-5v-7H9v7H4a1 1 0 0 1-1-1z'/>",
        "economy" => "<ellipse cx='12' cy='6' rx='8' ry='3'/><path d='M4 6v6c0 4 16 4 16 0V6M4 12v6c0 4 16 4 16 0v-6'/>",
        "leveling" => "<path d='m12 3 2.8 5.7 6.2.9-4.5 4.4 1.1 6.2-5.6-3-5.6 3 1.1-6.2L3 9.6l6.2-.9z'/>",
        "security" | "moderation" => "<path d='m12 3 8 3v6c0 5-8 9-8 9s-8-4-8-9V6z'/><path d='m8 12 3 3 5-6'/>",
        "commands" => "<path d='m8 7-5 5 5 5m8-10 5 5-5 5m-3-14-2 18'/>",
        "notifications" => "<path d='M18 8a6 6 0 0 0-12 0c0 7-3 7-3 9h18c0-2-3-2-3-9m-8 12a2 2 0 0 0 4 0'/>",
        "welcome" => "<path d='M15 21H5V3h10M10 12h12m-4-4 4 4-4 4'/>",
        "verification" => "<circle cx='12' cy='12' r='9'/><path d='m8 12 3 3 5-6'/>",
        "settings" => "<path d='M4 6h16M4 12h16M4 18h16'/><circle cx='8' cy='6' r='2'/><circle cx='16' cy='12' r='2'/><circle cx='10' cy='18' r='2'/>",
        "arrow" => "<path d='M5 12h14m-5-5 5 5-5 5'/>",
        "search" => "<circle cx='10.5' cy='10.5' r='6.5'/><path d='m16 16 5 5'/>",
        "menu" => "<path d='M4 6h16M4 12h16M4 18h16'/>",
        "check" => "<path d='m5 12 4 4L19 6'/>",
        _ => "<circle cx='12' cy='12' r='9'/><path d='M12 8v5m0 3v.1'/>",
    };
    format!("<svg class=\"icon\" viewBox=\"0 0 24 24\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"1.65\" stroke-linecap=\"round\" stroke-linejoin=\"round\" aria-hidden=\"true\">{path}</svg>")
}

pub fn section(title: &str) -> &'static str {
    let title = title.to_ascii_lowercase();
    for (needle, section) in [("economy", "economy"), ("level", "leveling"), ("security", "security"),
        ("moderation", "moderation"), ("command", "commands"), ("notification", "notifications"),
        ("welcome", "welcome"), ("verification", "verification"), ("setting", "settings")] {
        if title.contains(needle) { return section; }
    }
    "overview"
}

pub fn server(id: &str, title: &str, body: &str) -> String {
    page(Some(id), section(title), title, body, None)
}

pub fn page(id: Option<&str>, active: &str, title: &str, body: &str, user: Option<&str>) -> String {
    let title = html_escape(title);
    let mut links = String::new();
    let all_active = if id.is_none() { " active" } else { "" };
    links.push_str(&format!("<a class=\"nav-link{all_active}\" href=\"/dashboard\" {}>{}<span>Your servers</span></a>", if id.is_none() { "aria-current=\"page\"" } else { "" }, icon("servers")));
    if let Some(id) = id {
        let id = html_escape(id);
        links.push_str("<div class=\"nav-group-label\">WORKSPACE</div>");
        for (key, label) in [("overview", "Overview"), ("economy", "Economy & shop"), ("leveling", "Leveling & roles"), ("moderation", "Moderation"),
            ("security", "Security"), ("welcome", "Welcome"), ("verification", "Verification"), ("notifications", "Notifications"), ("commands", "Commands"), ("settings", "Server settings")] {
            let url = if key == "overview" { format!("/server/{id}") } else { format!("/server/{id}/{key}") };
            links.push_str(&format!("<a class=\"nav-link{}\" href=\"{}\" {}>{}<span>{}</span></a>", if key == active { " active" } else { "" }, url, if key == active { "aria-current=\"page\"" } else { "" }, icon(key), label));
        }
    } else {
        links.push_str("<div class=\"nav-group-label\">GETTING STARTED</div><p class=\"sidebar-hint\">Choose a server to manage its community, rewards and settings.</p>");
    }
    let username = html_escape(user.unwrap_or("Server workspace"));
    let initial = user.and_then(|name| name.chars().next()).unwrap_or('N').to_uppercase().collect::<String>();
    let css = "/assets/dashboard.css?v=20261027";
    format!(r#"<!doctype html><html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1"><meta name="theme-color" content="#101418"><title>{title} · NovaBot</title><link rel="stylesheet" href="{css}"><script src="/assets/dashboard.js?v=20261027" defer></script></head>
<body><a class="skip-link" href="#main-content">Skip to content</a><div class="app-shell"><aside class="app-sidebar" id="workspace-navigation" aria-label="Dashboard navigation"><a class="brand" href="/dashboard"><span class="brand-mark"><svg viewBox="0 0 32 32" fill="none" aria-hidden="true"><path d="M9 24V8l14 16V8" stroke="currentColor" stroke-width="3" stroke-linecap="round" stroke-linejoin="round"/></svg></span><span>nova<span class="brand-light">bot</span><small>COMMUNITY, CONNECTED.</small></span></a><nav>{links}</nav><div class="sidebar-help"><span class="help-orbit">?</span><div><strong>A little help?</strong><p>Try <code>!help</code> in Discord.</p></div></div><div class="sidebar-footer"><span class="tiny-orbit"></span> Made for your community</div></aside><div class="workspace"><header class="app-topbar"><div class="breadcrumb"><button type="button" class="menu-button" data-menu-toggle aria-controls="workspace-navigation" aria-expanded="false" aria-label="Toggle navigation">{menu}</button><a href="/dashboard">Dashboard</a><span class="crumb-separator">/</span><span>{title}</span></div><div class="account"><span class="avatar">{initial}</span><span class="account-name">{username}</span><a class="sign-out" href="/logout">Sign out</a></div></header><main id="main-content" class="page-main"><header class="page-heading"><div class="eyebrow"><span></span> YOUR COMMUNITY SPACE</div><h1>{title}</h1></header><div class="page-content">{body}</div><footer class="page-footer"><span>NovaBot <span class="footer-dot">·</span> A little less admin. A lot more community.</span><a href="/dashboard">Your servers {arrow}</a></footer></main></div></div></body></html>"#,
        initial = html_escape(&initial), menu = icon("menu"), arrow = icon("arrow"))
}

// Retain the authored form markup and URLs while upgrading older templates to
// the common shell. Their old head/styles are intentionally not carried over.
pub fn legacy(html: &str, id: &str, title: &str) -> String {
    let body = html.find("<body").and_then(|start| html[start..].find('>').map(|offset| start + offset + 1))
        .and_then(|start| html.rfind("</body>").map(|end| &html[start..end])).unwrap_or(html);
    server(id, title, &format!("<div class=\"legacy-content\">{body}</div>"))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn shell_marks_the_current_section_and_escapes_names() {
        let html = page(Some("123"), "leveling", "<Leveling>", "<p>Body</p>", Some("<User>"));
        assert!(html.contains("&lt;User&gt;"));
        assert!(html.contains("class=\"nav-link active\" href=\"/server/123/leveling\" aria-current=\"page\""));
        assert!(html.contains("aria-controls=\"workspace-navigation\""));
        assert!(!html.contains("<User>"));
    }
    #[test]
    fn legacy_forms_keep_actions_and_fields_without_a_nested_document() {
        let old = "<html><head><style>OLD</style></head><body class='old'><form method='post' action='/server/1/settings'><input name='prefix' value='!'></form></body></html>";
        let html = legacy(old, "1", "Server settings");
        assert!(html.contains("action='/server/1/settings'"));
        assert!(html.contains("name='prefix' value='!'"));
        assert_eq!(html.matches("<html").count(), 1);
        assert!(!html.contains("<style>OLD</style>"));
    }
}
