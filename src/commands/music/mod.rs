pub mod join;
pub mod leave;
pub mod play;
pub mod skip;
pub mod pause;
pub mod resume;
pub mod stop;
pub mod queue;
pub mod nowplaying;
pub mod volume;
pub mod playlist;

use serenity::{
    client::Context,
    model::{
        channel::Message,
        id::ChannelId,
    },
};

/// Gets the voice channel that the user is currently connected to.
pub async fn user_voice_channel(
    ctx: &Context,
    msg: &Message,
) -> Option<ChannelId> {
    let guild_id = msg.guild_id?;

    let guild = ctx.cache.guild(guild_id)?;

    guild
        .voice_states
        .get(&msg.author.id)
        .and_then(|state| state.channel_id)
}

/// Sends a normal message to the command channel.
pub async fn say(
    ctx: &Context,
    msg: &Message,
    text: &str,
) {
    if let Err(error) = msg.channel_id.say(&ctx.http, text).await {
        eprintln!("Error sending message: {:?}", error);
    }
}