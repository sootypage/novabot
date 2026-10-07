use serenity::{
    model::channel::Message,
    prelude::*,
};

use crate::{
    commands::server::settings::ServerSettings,
    storage,
};

pub async fn execute(
    ctx: &Context,
    msg: &Message,
    _args: &[&str],
) {
    let guild_id = match msg.guild_id {
        Some(id) => id,
        None => {
            let _ = msg
                .channel_id
                .say(
                    &ctx.http,
                    "❌ This command can only be used in a server.",
                )
                .await;

            return;
        }
    };

    let settings: ServerSettings =
        match storage::load_json(
            guild_id.get(),
            "settings.json",
        ) {
            Ok(Some(settings)) => settings,

            Ok(None) => ServerSettings::default(),

            Err(error) => {
                eprintln!(
                    "Failed to load verification settings: {:?}",
                    error
                );

                return;
            }
        };

    if !settings.verification_enabled {
        let _ = msg
            .channel_id
            .say(
                &ctx.http,
                "❌ Verification is not enabled on this server.",
            )
            .await;

        return;
    }

    let role_id = match settings.verification_role {
        Some(role_id) => serenity::model::id::RoleId::new(role_id),

        None => {
            let _ = msg
                .channel_id
                .say(
                    &ctx.http,
                    "❌ Verification is enabled, but no verification role has been configured.",
                )
                .await;

            return;
        }
    };

    let member = match guild_id.member(
        &ctx.http,
        msg.author.id,
    ).await {
        Ok(member) => member,

        Err(error) => {
            eprintln!(
                "Failed to retrieve member for verification: {:?}",
                error
            );

            return;
        }
    };

    if member.roles.contains(&role_id) {
        let _ = msg
            .channel_id
            .say(
                &ctx.http,
                "✅ You are already verified!",
            )
            .await;

        return;
    }

    if let Err(error) = member
        .add_role(
            &ctx.http,
            role_id,
        )
        .await
    {
        eprintln!(
            "Failed to give verification role: {:?}",
            error
        );

        let _ = msg
            .channel_id
            .say(
                &ctx.http,
                "❌ I couldn't give you the verification role. Make sure my bot role is above the verification role.",
            )
            .await;

        return;
    }

    let _ = msg
        .channel_id
        .say(
            &ctx.http,
            format!(
                "✅ <@{}> you are now verified!",
                msg.author.id.get()
            ),
        )
        .await;
}