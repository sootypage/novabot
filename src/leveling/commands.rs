use super::storage;
use serenity::all::*;

pub async fn execute_rank(ctx: &Context, msg: &Message, args: &[&str]) {
    respond(ctx, msg, args, false).await;
}
pub async fn execute_level(ctx: &Context, msg: &Message, args: &[&str]) {
    respond(ctx, msg, args, true).await;
}
async fn respond(ctx: &Context, msg: &Message, args: &[&str], compact: bool) {
    let result = async {
        let guild = msg
            .guild_id
            .ok_or_else(|| anyhow::anyhow!("Use leveling commands in a server."))?;
        let user = args
            .first()
            .map(|s| crate::community::models::snowflake(s))
            .transpose()?
            .map(UserId::new)
            .unwrap_or(msg.author.id);
        guild.member(&ctx.http, user).await?;
        let record = storage::transaction(guild.get(), Some(user.get()), |data| {
            Ok(data.users[&user.to_string()].clone())
        })?;
        if user == msg.author.id {
            if let Err(e) = super::sync_roles(ctx, guild, user).await {
                eprintln!("Rank role sync: {:#}", e);
            }
        }
        let level = storage::level_from_xp(record.xp);
        if compact {
            crate::community::say(
                ctx,
                msg.channel_id,
                format!(
                    "<@{}> is **Level {}**, with **{} XP**. Next level: {} more XP.",
                    user,
                    level,
                    record.xp,
                    storage::xp_to_next_level(record.xp)
                ),
            )
            .await?;
        } else {
            let progress = storage::progress(record.xp);
            let bar =
                "▓".repeat((progress / 10) as usize) + &"░".repeat((10 - progress / 10) as usize);
            let embed = CreateEmbed::new()
                .title("Server rank")
                .description(format!("<@{}>'s progress", user))
                .field("Level", level.to_string(), true)
                .field("Total XP", record.xp.to_string(), true)
                .field("Messages", record.messages.to_string(), true)
                .field(
                    "XP to next level",
                    storage::xp_to_next_level(record.xp).to_string(),
                    true,
                )
                .field("Progress", format!("{} {}%", bar, progress), false)
                .color(0x5865F2);
            msg.channel_id
                .send_message(
                    &ctx.http,
                    CreateMessage::new()
                        .embed(embed)
                        .allowed_mentions(CreateAllowedMentions::new()),
                )
                .await?;
        }
        Ok::<(), anyhow::Error>(())
    }
    .await;
    if let Err(e) = result {
        let _ = crate::community::say(ctx, msg.channel_id, format!("Leveling: {}", e)).await;
    }
}

pub async fn execute_xpleaderboard(ctx: &Context, msg: &Message, _args: &[&str]) {
    let result = (|| -> anyhow::Result<String> {
        let guild = msg
            .guild_id
            .ok_or_else(|| anyhow::anyhow!("Use this in a server."))?;
        let data = storage::read(guild.get())?;
        let mut users: Vec<_> = data.users.iter().collect();
        users.sort_by_key(|(id, user)| (std::cmp::Reverse(user.xp), *id));
        Ok(format!(
            "**Server XP leaderboard**\n{}",
            if users.is_empty() {
                "No XP recorded yet.".into()
            } else {
                users
                    .iter()
                    .take(10)
                    .enumerate()
                    .map(|(i, (id, user))| {
                        format!(
                            "{}. <@{}> — Level {} ({} XP)",
                            i + 1,
                            id,
                            storage::level_from_xp(user.xp),
                            user.xp
                        )
                    })
                    .collect::<Vec<_>>()
                    .join("\n")
            }
        ))
    })();
    let _ = crate::community::say(
        ctx,
        msg.channel_id,
        result.unwrap_or_else(|e| format!("Leveling: {}", e)),
    )
    .await;
}

pub async fn execute_levelroles(ctx: &Context, msg: &Message, _args: &[&str]) {
    let result = (|| -> anyhow::Result<String> {
        let guild = msg
            .guild_id
            .ok_or_else(|| anyhow::anyhow!("Use this in a server."))?;
        let data = storage::read(guild.get())?;
        let lines = data
            .settings
            .rewards
            .iter()
            .take(25)
            .map(|(level, role)| format!("Level {} → <@&{}>", level, role))
            .collect::<Vec<_>>();
        Ok(if lines.is_empty() {
            "No level rewards configured. Add them in Dashboard → Leveling.".into()
        } else {
            format!("**Level rewards**\n{}", lines.join("\n"))
        })
    })();
    let _ = crate::community::say(
        ctx,
        msg.channel_id,
        result.unwrap_or_else(|e| format!("Leveling: {}", e)),
    )
    .await;
}
