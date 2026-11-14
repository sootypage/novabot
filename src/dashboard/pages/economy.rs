use crate::{
    commands::economy::engine::{self, Settings, ShopItem, MAX_COINS},
    dashboard::{
        feature_ui::{self as ui, Access},
        helpers::html_escape as e,
        state::DashboardState,
    },
};
use anyhow::{ensure, Result};
use axum::{
    extract::{Path, Query, State},
    http::HeaderMap,
    response::{Html, IntoResponse, Redirect, Response},
    Form,
};
use serde::Deserialize;
use std::collections::HashMap;

#[derive(Default, Deserialize)]
#[serde(default)]
pub struct EconomyForm {
    pub csrf: String,
    pub action: String,
    pub enabled: Option<String>,
    pub currency_name: String,
    pub currency_symbol: String,
    pub daily_reward: Option<u64>,
    pub streak_bonus: Option<u64>,
    pub weekly_reward: Option<u64>,
    pub monthly_reward: Option<u64>,
    pub work_min: Option<u64>,
    pub work_max: Option<u64>,
    pub work_cooldown: Option<u64>,
    pub activity_cooldown: Option<u64>,
    pub gambling_enabled: Option<String>,
    pub robbery_enabled: Option<String>,
    pub max_bet: Option<u64>,
    pub sell_percent: Option<u64>,
    pub item_id: String,
    pub item_name: String,
    pub item_description: String,
    pub item_price: Option<u64>,
    pub item_enabled: Option<String>,
    pub user_id: Option<u64>,
    pub amount: Option<u64>,
    pub balance_kind: String,
    pub mode: String,
    pub reason: String,
}

fn required<T>(value: Option<T>) -> Result<T> {
    value.ok_or_else(|| anyhow::anyhow!("A required form value is missing."))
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
    match render(&access, query.contains_key("saved")) {
        Ok(html) => Html(html).into_response(),
        Err(error) => ui::error(&id, "Economy", error),
    }
}

fn render(access: &Access, saved: bool) -> Result<String> {
    let data = engine::read(access.id.get())?;
    let s = &data.settings;
    let wallet: u128 = data.accounts.values().map(|a| a.wallet as u128).sum();
    let bank: u128 = data.accounts.values().map(|a| a.bank as u128).sum();
    let stats = format!("<div class=\"stats\"><div class=\"stat\"><small>Registered members</small><strong>{}</strong></div><div class=\"stat\"><small>Wallet circulation</small><strong>{} {}</strong></div><div class=\"stat\"><small>Bank savings</small><strong>{} {}</strong></div><div class=\"stat\"><small>Shop listings</small><strong>{}</strong></div></div>", data.accounts.len(), e(&s.currency_symbol), wallet, e(&s.currency_symbol), bank, data.shop.values().filter(|i| i.enabled).count());
    let fields = [
        ui::number(
            "daily_reward",
            "Daily reward",
            s.daily_reward,
            0,
            1000000000,
        ),
        ui::number(
            "streak_bonus",
            "Daily streak bonus (up to 6 extra days)",
            s.streak_bonus,
            0,
            1000000000,
        ),
        ui::number(
            "weekly_reward",
            "Weekly reward",
            s.weekly_reward,
            0,
            1000000000,
        ),
        ui::number(
            "monthly_reward",
            "Monthly reward (30 days)",
            s.monthly_reward,
            0,
            1000000000,
        ),
        ui::number("work_min", "Minimum work payout", s.work_min, 0, 1000000),
        ui::number("work_max", "Maximum work payout", s.work_max, 0, 1000000),
        ui::number(
            "work_cooldown",
            "Work cooldown (seconds)",
            s.work_cooldown,
            10,
            86400,
        ),
        ui::number(
            "activity_cooldown",
            "Gathering cooldown per activity (seconds)",
            s.activity_cooldown,
            10,
            86400,
        ),
        ui::number("max_bet", "Maximum wager", s.max_bet, 1, 1000000000),
        ui::number(
            "sell_percent",
            "Shop resale percentage",
            s.sell_percent,
            0,
            100,
        ),
    ]
    .join("");
    let settings = format!(
        r#"<section class="card"><h2>Currency and rewards</h2><form method="post">{}{}<div class="grid"><label>Currency name<input name="currency_name" value="{}" maxlength="32" required></label><label>Currency symbol<input name="currency_symbol" value="{}" maxlength="8" required></label></div><div class="grid">{}</div>{}{}<button>Save economy settings</button></form><p class="muted">Daily claims use a 24-hour cooldown. Claim again within 48 hours to keep your streak. Quests reset at midnight UTC. Robbery affects wallets, never bank savings.</p></section>"#,
        ui::hidden(access, "settings"),
        ui::toggle("enabled", "Enable this server's economy", s.enabled),
        e(&s.currency_name),
        e(&s.currency_symbol),
        fields,
        ui::toggle(
            "gambling_enabled",
            "Enable coinflip, slots and gamble (virtual coins only)",
            s.gambling_enabled
        ),
        ui::toggle(
            "robbery_enabled",
            "Enable fictional crime and member robberies",
            s.robbery_enabled
        )
    );
    let shop_rows = data.shop.iter().map(|(id, item)| format!(r#"<tr><td><strong>{}</strong><br><code>{}</code><br><small>{}</small></td><td>{}</td><td>{}</td><td><form method="post">{}<input type="hidden" name="item_id" value="{}"><button class="danger">Disable</button></form></td></tr>"#,
        e(&item.name), e(id), e(&item.description), e(&s.money(item.price)), if item.enabled { "Available" } else { "Disabled" }, ui::hidden(access, "disable_item"), e(id))).collect::<String>();
    let shop = format!(
        r#"<section class="card"><h2>Server shop</h2><p class="muted">Tools fishing_rod, pickaxe and hunting_bow double their activity's rewards. A padlock blocks one robbery. Other items are collectibles. Editing an existing ID updates its listing and current resale value.</p><div class="table-wrap"><table><thead><tr><th>Item</th><th>Price</th><th>Status</th><th>Action</th></tr></thead><tbody>{}</tbody></table></div><h3>Add or update a listing</h3><form method="post">{}<div class="grid"><label>Item ID<input name="item_id" pattern="[a-z0-9_]+" maxlength="32" placeholder="fishing_rod" required></label><label>Display name<input name="item_name" maxlength="80" required></label>{}</div><label>Description<input name="item_description" maxlength="250"></label>{}<button>Save item</button></form></section>"#,
        shop_rows,
        ui::hidden(access, "item"),
        ui::number("item_price", "Price", 500, 1, 1000000000),
        ui::toggle("item_enabled", "Available to buy", true)
    );
    let adjustment = format!(
        r#"<section class="card"><h2>Manage a member's balance</h2><p class="muted">Changes are recorded in the recent activity log. Copy the member ID using Discord Developer Mode.</p><form method="post">{}<div class="grid"><label>Member ID<input name="user_id" inputmode="numeric" pattern="[0-9]+" required></label><label>Balance<select name="balance_kind"><option value="wallet">Wallet</option><option value="bank">Bank</option></select></label><label>Operation<select name="mode"><option value="add">Add coins</option><option value="remove">Remove coins</option><option value="set">Set balance</option></select></label>{}</div><label>Reason<input name="reason" minlength="3" maxlength="200" required></label><button>Apply balance change</button></form></section>"#,
        ui::hidden(access, "adjust"),
        ui::number("amount", "Amount", 0, 0, MAX_COINS)
    );
    let mut leaders: Vec<_> = data.accounts.iter().collect();
    leaders.sort_by_key(|(id, a)| (std::cmp::Reverse(a.wallet.saturating_add(a.bank)), *id));
    let leaders = leaders
        .iter()
        .take(10)
        .enumerate()
        .map(|(i, (id, a))| {
            format!(
                "<tr><td>{}</td><td><code>{}</code></td><td>{}</td><td>{}</td></tr>",
                i + 1,
                e(id),
                e(&s.money(a.wallet)),
                e(&s.money(a.bank))
            )
        })
        .collect::<String>();
    let history = data
        .history
        .iter()
        .rev()
        .take(15)
        .map(|entry| {
            format!(
                "<tr><td>{}</td><td><code>{}</code></td><td>{}</td></tr>",
                chrono::DateTime::from_timestamp(entry.at, 0)
                    .map(|d| d.format("%d %b %H:%M UTC").to_string())
                    .unwrap_or_default(),
                entry.actor,
                e(&entry.action)
            )
        })
        .collect::<String>();
    let tables = format!(
        r#"<div class="split"><section class="card"><h2>Wealth leaderboard</h2><div class="table-wrap"><table><thead><tr><th>#</th><th>Member ID</th><th>Wallet</th><th>Bank</th></tr></thead><tbody>{}</tbody></table></div></section><section class="card"><h2>Recent activity</h2><div class="table-wrap"><table><thead><tr><th>Time</th><th>Member ID</th><th>Action</th></tr></thead><tbody>{}</tbody></table></div></section></div>"#,
        leaders, history
    );
    let commands = "<section class='card'><h2>Try it in Discord</h2><p><code>!daily</code> · <code>!weekly</code> · <code>!monthly</code> · <code>!jobs</code> · <code>!work</code> · <code>!fish</code> · <code>!mine</code> · <code>!hunt</code> · <code>!shop</code> · <code>!buy fishing_rod</code> · <code>!inventory</code> · <code>!quests</code> · <code>!profile</code> · <code>!cooldowns</code></p><p>Full usage: <code>!help economy</code>. Command switches are on the Commands page.</p></section>";
    Ok(ui::layout(&access.id.to_string(), "Economy", &format!("<p class='muted'>Build a server shop, tune rewards and see real balances for {}.</p>{}{}{}{}{}{}{}", e(&access.guild.name), if saved { "<div class='notice'>Changes saved.</div>" } else { "" }, stats, settings, shop, adjustment, tables, commands)))
}

pub async fn save(
    State(state): State<DashboardState>,
    Path(id): Path<String>,
    headers: HeaderMap,
    Form(form): Form<EconomyForm>,
) -> Response {
    let access = match ui::authorize(&state, &headers, &id).await {
        Ok(a) => a,
        Err(r) => return r,
    };
    let result = apply(&access, form).await;
    match result {
        Ok(()) => Redirect::to(&format!("/server/{}/economy?saved=1", access.id)).into_response(),
        Err(error) => ui::error(&id, "Economy", error),
    }
}

async fn apply(access: &Access, form: EconomyForm) -> Result<()> {
    ui::csrf(access, &form.csrf)?;
    match form.action.as_str() {
        "settings" => {
            let settings = Settings {
                enabled: form.enabled.is_some(),
                currency_name: form.currency_name.trim().into(),
                currency_symbol: form.currency_symbol.trim().into(),
                daily_reward: required(form.daily_reward)?,
                streak_bonus: required(form.streak_bonus)?,
                weekly_reward: required(form.weekly_reward)?,
                monthly_reward: required(form.monthly_reward)?,
                work_min: required(form.work_min)?,
                work_max: required(form.work_max)?,
                work_cooldown: required(form.work_cooldown)?,
                activity_cooldown: required(form.activity_cooldown)?,
                gambling_enabled: form.gambling_enabled.is_some(),
                robbery_enabled: form.robbery_enabled.is_some(),
                max_bet: required(form.max_bet)?,
                sell_percent: required(form.sell_percent)?,
            };
            settings.validate()?;
            engine::transaction(access.id.get(), &[], |data| {
                data.settings = settings;
                engine::record(
                    data,
                    access.actor.user.id.get(),
                    "Updated economy settings".into(),
                );
                Ok(())
            })?;
        }
        "item" => {
            let item = ShopItem {
                name: form.item_name.trim().into(),
                description: form.item_description.trim().into(),
                price: required(form.item_price)?,
                enabled: form.item_enabled.is_some(),
            };
            item.validate(&form.item_id)?;
            engine::transaction(access.id.get(), &[], |data| {
                ensure!(
                    data.shop.contains_key(&form.item_id) || data.shop.len() < 100,
                    "Maximum 100 shop listings."
                );
                data.shop.insert(form.item_id.clone(), item);
                engine::record(
                    data,
                    access.actor.user.id.get(),
                    format!("Saved shop item {}", form.item_id),
                );
                Ok(())
            })?;
        }
        "disable_item" => {
            engine::transaction(access.id.get(), &[], |data| {
                data.shop
                    .get_mut(&form.item_id)
                    .ok_or_else(|| anyhow::anyhow!("Item not found."))?
                    .enabled = false;
                engine::record(
                    data,
                    access.actor.user.id.get(),
                    format!("Disabled shop item {}", form.item_id),
                );
                Ok(())
            })?;
        }
        "adjust" => {
            let user = required(form.user_id)?;
            ensure!(user > 0, "Choose a valid member ID.");
            let member = access
                .id
                .member(&access.http, serenity::all::UserId::new(user))
                .await?;
            ensure!(!member.user.bot, "Choose a human member of this server.");
            let amount = required(form.amount)?;
            ensure!(amount <= MAX_COINS, "Balance limit exceeded.");
            ensure!(
                (3..=200).contains(&form.reason.trim().chars().count()),
                "Give a reason of 3-200 characters."
            );
            engine::transaction(access.id.get(), &[user], |data| {
                let account = data.accounts.get_mut(&user.to_string()).unwrap();
                let balance = match form.balance_kind.as_str() {
                    "wallet" => &mut account.wallet,
                    "bank" => &mut account.bank,
                    _ => anyhow::bail!("Choose wallet or bank."),
                };
                *balance = match form.mode.as_str() {
                    "add" => balance
                        .checked_add(amount)
                        .filter(|&n| n <= MAX_COINS)
                        .ok_or_else(|| anyhow::anyhow!("Balance limit exceeded."))?,
                    "remove" => balance
                        .checked_sub(amount)
                        .ok_or_else(|| anyhow::anyhow!("Cannot remove more than the balance."))?,
                    "set" => amount,
                    _ => anyhow::bail!("Choose add, remove or set."),
                };
                engine::record(
                    data,
                    access.actor.user.id.get(),
                    format!(
                        "{} {} coins in {} for {}: {}",
                        form.mode,
                        amount,
                        form.balance_kind,
                        user,
                        form.reason.trim()
                    ),
                );
                Ok(())
            })?;
        }
        _ => anyhow::bail!("Unknown economy form action."),
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[tokio::test]
    async fn shop_forms_require_csrf_and_the_page_shows_real_balances_safely() {
        let ids = crate::storage::TestStores::new(2);
        let (guild, user) = (ids.0[0], ids.0[1]);
        let access = ui::test_access(guild);
        assert!(apply(
            &access,
            EconomyForm {
                action: "item".into(),
                ..Default::default()
            }
        )
        .await
        .is_err());
        apply(
            &access,
            EconomyForm {
                csrf: access.csrf.clone(),
                action: "item".into(),
                item_id: "test_item".into(),
                item_name: "<script>alert(1)</script>".into(),
                item_price: Some(50),
                item_enabled: Some("on".into()),
                ..Default::default()
            },
        )
        .await
        .unwrap();
        engine::transaction(guild, &[user], |data| {
            data.accounts.get_mut(&user.to_string()).unwrap().wallet = 12345;
            Ok(())
        })
        .unwrap();
        let html = render(&access, true).unwrap();
        assert!(html.contains("12345"));
        assert!(!html.contains("<script>"));
        assert!(html.contains("&lt;script&gt;"));
        assert_eq!(
            html.matches("<form").count(),
            html.matches("name=\"csrf\"").count()
        );
    }
}
