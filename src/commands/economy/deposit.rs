use serenity::all::{Context, Message};

pub async fn execute(ctx: &Context, msg: &Message, args: &[&str]) {
    super::commands::execute(ctx, msg, "deposit", args).await;
}
