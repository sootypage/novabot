use crate::{
    dashboard::{
        feature_ui::{self as ui, Access},
        helpers::html_escape as e,
        state::DashboardState,
    },
    leveling::storage,
};
use anyhow::{ensure, Result};
use axum::{
    extract::{Path, Query, State},
    http::HeaderMap,
    response::{Html, IntoResponse, Redirect, Response},
    Form,
};
use serde::Deserialize;
use serenity::all::*;
use std::collections::HashMap;

#[derive(Default, Deserialize)]
#[serde(default)]
pub struct LevelForm {
    pub csrf: String,
    pub action: String,
    pub enabled: Option<String>,
    pub xp_min: Option<u64>,
    pub xp_max: Option<u64>,
    pub cooldown_seconds: Option<u64>,
    pub announcements: Option<String>,
    pub announcement_channel: Option<u64>,
    pub stack_rewards: Option<String>,
    pub level: Option<u64>,
    pub role_id: Option<u64>,
}

fn top(member: &Member, guild: &PartialGuild) -> u16 {
    member
        .roles
        .iter()
        .filter_map(|id| guild.roles.get(id))
        .map(|r| r.position)
        .max()
        .unwrap_or(0)
}

async fn bot_member(access: &Access) -> Result<Member> {
    let user = access.http.get_current_user().await?;
    Ok(access.id.member(&access.http, user.id).await?)
}

fn reward_role_allowed(access: &Access, bot: &Member, role: &Role, support_roles: &[u64]) -> bool {
    crate::community::reaction_roles::self_assignable(role, access.id)
        && role.position < top(bot, &access.guild)
        && (access.actor.user.id == access.guild.owner_id
            || role.position < top(&access.actor, &access.guild))
        && !support_roles.contains(&role.id.get())
}

fn support_roles(access: &Access) -> Result<Vec<u64>> {
    let community = crate::community::load(access.id)?;
    let mut roles: Vec<_> = community
        .tickets
        .values()
        .map(|t| t.support_role_id)
        .collect();
    if let Some(config) = community.ticket_config {
        roles.push(config.support_role_id);
    }
    Ok(roles)
}

pub async fn page(
    State(state): State<DashboardState>,
    Path(id): Path<String>,
    headers: HeaderMap,
    Query(query): Query<HashMap<String, String>>,
) -> Response {
    let access = match ui::authorize(&state, &headers, &id).await {
        Ok(a) => a,
        Err(r) => return r,
    };
    match render(&access, query.contains_key("saved")).await {
        Ok(html) => Html(html).into_response(),
        Err(error) => ui::error(&id, "Leveling & roles", error),
    }
}

async fn render(access: &Access, saved: bool) -> Result<String> {
    let data = storage::read(access.id.get())?;
    let bot = bot_member(access).await?;
    let channels = access.id.channels(&access.http).await?;
    render_data(access, &data, &bot, &channels, saved)
}

fn render_data(
    access: &Access,
    data: &storage::Data,
    bot: &Member,
    channels: &HashMap<ChannelId, GuildChannel>,
    saved: bool,
) -> Result<String> {
    let settings = &data.settings;
    let support = support_roles(access)?;
    let mut roles: Vec<_> = access
        .guild
        .roles
        .values()
        .filter(|role| reward_role_allowed(access, &bot, role, &support))
        .collect();
    roles.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
    let role_options = roles
        .iter()
        .map(|role| format!("<option value=\"{}\">{}</option>", role.id, e(&role.name)))
        .collect::<String>();
    let mut channels: Vec<_> = channels
        .values()
        .filter(|channel| matches!(channel.kind, ChannelType::Text | ChannelType::News))
        .collect();
    channels.sort_by_key(|channel| channel.position);
    let channel_options = channels
        .iter()
        .map(|channel| {
            format!(
                "<option value=\"{}\" {}>#{}</option>",
                channel.id,
                if settings.announcement_channel == Some(channel.id.get()) {
                    "selected"
                } else {
                    ""
                },
                e(&channel.name)
            )
        })
        .collect::<String>();
    let total_xp: u128 = data.users.values().map(|user| user.xp as u128).sum();
    let top_level = data
        .users
        .values()
        .map(|user| storage::level_from_xp(user.xp))
        .max()
        .unwrap_or(0);
    let stats = format!("<div class=\"stats\"><div class=\"stat\"><small>Tracked members</small><strong>{}</strong></div><div class=\"stat\"><small>Total server XP</small><strong>{}</strong></div><div class=\"stat\"><small>Highest level</small><strong>{}</strong></div><div class=\"stat\"><small>Role milestones</small><strong>{}</strong></div></div>", data.users.len(), total_xp, top_level, settings.rewards.len());
    let settings_form = format!(
        r#"<section class="card"><h2>XP and announcements</h2><form method="post">{}{}<div class="grid">{}{}{}</div>{}<label>Level-up announcement channel<select name="announcement_channel"><option value="0">Channel where the member levels up</option>{}</select></label>{}<button>Save leveling settings</button></form><p class="muted">XP thresholds: level 1 = 100 XP, level 2 = 400 XP, level 3 = 900 XP. Reward roles are checked on members' next message, or when they run !rank. Moderated messages do not earn XP.</p></section>"#,
        ui::hidden(access, "settings"),
        ui::toggle(
            "enabled",
            "Enable XP and automatic reward roles",
            settings.enabled
        ),
        ui::number(
            "xp_min",
            "Minimum XP per eligible message",
            settings.xp_min,
            0,
            1000
        ),
        ui::number(
            "xp_max",
            "Maximum XP per eligible message",
            settings.xp_max,
            0,
            1000
        ),
        ui::number(
            "cooldown_seconds",
            "XP cooldown (seconds)",
            settings.cooldown_seconds,
            15,
            3600
        ),
        ui::toggle(
            "announcements",
            "Announce level-ups",
            settings.announcements
        ),
        channel_options,
        ui::toggle(
            "stack_rewards",
            "Keep all earned reward roles (uncheck for highest reward only)",
            settings.stack_rewards
        )
    );
    let rows = settings.rewards.iter().map(|(level, role)| {
        let name = access.guild.roles.get(&RoleId::new(*role)).map(|r| r.name.as_str()).unwrap_or("Deleted role — remove this milestone");
        format!(r#"<tr><td><strong>Level {}</strong></td><td>{}<br><small>{}</small></td><td>{} XP</td><td><form method="post">{}<input type="hidden" name="level" value="{}"><button class="danger">Remove</button></form></td></tr>"#,
            level, e(name), role, storage::xp_for_level(*level), ui::hidden(access, "remove_reward"), level)
    }).collect::<String>();
    let role_warning = if roles.is_empty() {
        "<div class='notice'>No eligible roles found. Create a regular member role and move the bot's role above it. Staff and ticket-support roles cannot be level rewards.</div>"
    } else {
        ""
    };
    let permissions = ui::base_permissions(&access.guild, &bot);
    let permission_warning = if permissions
        .intersects(Permissions::ADMINISTRATOR | Permissions::MANAGE_ROLES)
    {
        ""
    } else {
        "<div class='notice'>The bot needs Manage Roles before it can grant level rewards.</div>"
    };
    let rewards = format!(
        r#"<section class="card"><h2>Level reward roles</h2><p class="muted">Add a milestone for each reward, such as level 1 → Newcomer and level 5 → Regular. Selecting an existing level replaces its role. Each role can belong to one milestone.</p>{}{}<div class="table-wrap"><table><thead><tr><th>Milestone</th><th>Discord role</th><th>Threshold</th><th>Action</th></tr></thead><tbody>{}</tbody></table></div><h3>Add or update a milestone</h3><form method="post">{}<div class="inline">{}<label>Reward role<select name="role_id" required><option value="">Choose a role</option>{}</select></label><label><button>Save reward role</button></label></div></form><p class="muted">With all-rewards mode, removing a milestone stops future grants but keeps roles already awarded. Highest-only mode can remove lower roles previously granted by NovaBot; it keeps them if the higher role fails to grant.</p></section>"#,
        role_warning,
        permission_warning,
        rows,
        ui::hidden(access, "reward"),
        ui::number("level", "Level", 1, 1, 10000),
        role_options
    );
    let mut leaders: Vec<_> = data.users.iter().collect();
    leaders.sort_by_key(|(id, user)| (std::cmp::Reverse(user.xp), *id));
    let leaders = leaders
        .iter()
        .take(20)
        .enumerate()
        .map(|(i, (id, user))| {
            format!(
                "<tr><td>{}</td><td><code>{}</code></td><td>{}</td><td>{}</td><td>{}</td></tr>",
                i + 1,
                e(id),
                storage::level_from_xp(user.xp),
                user.xp,
                user.messages
            )
        })
        .collect::<String>();
    let table = format!("<section class='card'><h2>Server XP leaderboard</h2><div class='table-wrap'><table><thead><tr><th>#</th><th>Member ID</th><th>Level</th><th>XP</th><th>Messages</th></tr></thead><tbody>{}</tbody></table></div><p class='muted'>Discord commands: !rank, !level, !levelroles and !xpleaderboard.</p></section>", leaders);
    Ok(ui::layout(&access.id.to_string(), "Leveling & reward roles", &format!("<p class='muted'>Reward participation in {} with levels and Discord roles.</p>{}{}{}{}{}", e(&access.guild.name), if saved { "<div class='notice'>Changes saved. Existing members receive newly earned roles on their next message or !rank.</div>" } else { "" }, stats, settings_form, rewards, table)))
}

pub async fn save(
    State(state): State<DashboardState>,
    Path(id): Path<String>,
    headers: HeaderMap,
    Form(form): Form<LevelForm>,
) -> Response {
    let access = match ui::authorize(&state, &headers, &id).await {
        Ok(a) => a,
        Err(r) => return r,
    };
    match apply(&access, form).await {
        Ok(()) => Redirect::to(&format!("/server/{}/leveling?saved=1", access.id)).into_response(),
        Err(error) => ui::error(&id, "Leveling & roles", error),
    }
}

async fn apply(access: &Access, form: LevelForm) -> Result<()> {
    ui::csrf(access, &form.csrf)?;
    let required = |value: Option<u64>| {
        value.ok_or_else(|| anyhow::anyhow!("A required form value is missing."))
    };
    if form.action == "settings" {
        let minimum = required(form.xp_min)?;
        let maximum = required(form.xp_max)?;
        let cooldown = required(form.cooldown_seconds)?;
        let channel = form.announcement_channel.filter(|&id| id > 0);
        if let Some(channel) = channel {
            let channel = ChannelId::new(channel)
                .to_channel(&access.http)
                .await?
                .guild()
                .ok_or_else(|| anyhow::anyhow!("Choose a server text channel."))?;
            ensure!(
                channel.guild_id == access.id
                    && matches!(channel.kind, ChannelType::Text | ChannelType::News),
                "Choose a text channel in this server."
            );
            let bot = bot_member(access).await?;
            ensure!(
                access
                    .guild
                    .user_permissions_in(&channel, &bot)
                    .contains(Permissions::VIEW_CHANNEL | Permissions::SEND_MESSAGES),
                "The bot cannot send to that channel."
            );
        }
        storage::transaction(access.id.get(), None, |data| {
            let settings = &mut data.settings;
            settings.enabled = form.enabled.is_some();
            settings.xp_min = minimum;
            settings.xp_max = maximum;
            settings.cooldown_seconds = cooldown;
            settings.announcements = form.announcements.is_some();
            settings.announcement_channel = channel;
            settings.stack_rewards = form.stack_rewards.is_some();
            settings.revision = settings.revision.saturating_add(1);
            settings.validate()
        })?;
    } else if form.action == "reward" {
        let level = required(form.level)?;
        let role_id = required(form.role_id)?;
        ensure!(role_id > 0, "Choose a valid role.");
        let role = access
            .guild
            .roles
            .get(&RoleId::new(role_id))
            .ok_or_else(|| anyhow::anyhow!("Role not found in this server."))?;
        let bot = bot_member(access).await?;
        ensure!(
            ui::base_permissions(&access.guild, &bot)
                .intersects(Permissions::MANAGE_ROLES | Permissions::ADMINISTRATOR),
            "Give the bot Manage Roles permission first."
        );
        ensure!(reward_role_allowed(access, &bot, role, &support_roles(access)?), "Choose a regular member role below both your role and the bot's role. Staff and ticket-support roles are not allowed.");
        storage::transaction(access.id.get(), None, |data| {
            data.settings.rewards.insert(level, role_id);
            data.settings.revision = data.settings.revision.saturating_add(1);
            data.settings.validate()
        })?;
    } else if form.action == "remove_reward" {
        let level = required(form.level)?;
        storage::transaction(access.id.get(), None, |data| {
            ensure!(
                data.settings.rewards.remove(&level).is_some(),
                "That milestone no longer exists."
            );
            data.settings.revision = data.settings.revision.saturating_add(1);
            Ok(())
        })?;
    } else {
        anyhow::bail!("Unknown leveling form action.");
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[tokio::test]
    async fn invalid_forms_do_not_change_xp_settings() {
        let ids = crate::storage::TestStores::new(1);
        let access = ui::test_access(ids.0[0]);
        assert!(apply(
            &access,
            LevelForm {
                action: "settings".into(),
                ..Default::default()
            }
        )
        .await
        .is_err());
        assert!(apply(
            &access,
            LevelForm {
                csrf: access.csrf.clone(),
                action: "settings".into(),
                xp_min: Some(500),
                xp_max: Some(1),
                cooldown_seconds: Some(60),
                ..Default::default()
            }
        )
        .await
        .is_err());
        assert_eq!(storage::read(access.id.get()).unwrap().settings.xp_min, 10);
    }
    #[test]
    fn role_dropdown_and_milestones_render_with_protected_forms() {
        let ids = crate::storage::TestStores::new(1);
        let mut access = ui::test_access(ids.0[0]);
        let mut bot_role = Role::default();
        bot_role.id = RoleId::new(10);
        bot_role.position = 20;
        bot_role.permissions = Permissions::MANAGE_ROLES;
        let mut reward = Role::default();
        reward.id = RoleId::new(11);
        reward.position = 2;
        reward.name = "<script>Reward</script>".into();
        access.guild.roles.insert(bot_role.id, bot_role);
        access.guild.roles.insert(reward.id, reward.clone());
        let mut bot = Member::default();
        bot.roles = vec![RoleId::new(10)];
        assert!(reward_role_allowed(&access, &bot, &reward, &[]));
        assert!(!reward_role_allowed(&access, &bot, &reward, &[11]));
        reward.permissions = Permissions::ADMINISTRATOR;
        assert!(!reward_role_allowed(&access, &bot, &reward, &[]));
        let mut data = storage::Data::default();
        data.settings.rewards.insert(1, 11);
        let html = render_data(&access, &data, &bot, &HashMap::new(), false).unwrap();
        assert!(!html.contains("<script>"));
        assert!(html.contains("&lt;script&gt;Reward"));
        assert!(html.contains("Level 1"));
        assert!(html.contains("name=\"role_id\""));
        assert_eq!(
            html.matches("<form").count(),
            html.matches("name=\"csrf\"").count()
        );
    }
}
