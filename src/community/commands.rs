use super::*;

pub async fn execute(ctx: &Context, msg: &Message, command: &str, args: &[&str]) {
    let result = async {
        let guild = msg
            .guild_id
            .ok_or_else(|| anyhow::anyhow!("Use this command in a server."))?;
        let manager = manager(ctx).await?;
        let _guard = manager.gate.lock().await;
        let mut state = load(guild)?;
        match command {
            "ticket" => tickets::command(ctx, msg, args, &mut state).await,
            "reactionrole" => reaction_roles::command(ctx, msg, args, &mut state).await,
            "poll" => scheduled::poll_command(ctx, msg, args, &mut state).await,
            "giveaway" => scheduled::giveaway_command(ctx, msg, args, &mut state).await,
            _ => Ok(()),
        }
    }
    .await;
    if let Err(error) = result {
        eprintln!("{} command: {:#}", command, error);
        let _ = say(
            ctx,
            msg.channel_id,
            format!("Could not complete the command: {}", error),
        )
        .await;
    }
}
