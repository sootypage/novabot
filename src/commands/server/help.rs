use serenity::{
    model::channel::Message,
    prelude::*,
};

pub async fn execute(ctx: &Context, msg: &Message, _args: &[&str]) {
    let response = "\
📖 **Discord Bot Help**

**🛡️ Moderation**
`!ban <user_id> [reason]` — Ban a member
`!kick <user_id>` — Kick a member
`!unban <user_id>` — Unban a member
`!warn <user_id> <reason>` — Warn a member
`!warnings <user_id>` — View a member's warnings

**⚙️ Server Configuration**
`!settings` — View server settings

**🎵 Music**
`!join` — Join your voice channel
`!leave` — Leave the voice channel
`!play <song>` — Play music
`!skip` — Skip the current song
`!pause` — Pause music
`!resume` — Resume music
`!stop` — Stop music
`!queue` — View the music queue
`!nowplaying` — Show the current song
`!volume <1-100>` — Change volume
`!playlist` — Manage playlists

**ℹ️ Server**
`!help` — Show this help menu
`!ping` — Check bot response time
`!serverinfo` — View server information
`!userinfo [@user]` — View user information
`!botinfo` — View bot information

**Prefixes**
The bot currently accepts:
`!` `,` `.` `?`

More commands are coming soon!
";

    let _ = msg
        .channel_id
        .say(&ctx.http, response)
        .await;
}