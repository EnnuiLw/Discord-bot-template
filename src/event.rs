use poise::{CreateReply, FrameworkError, serenity_prelude as serenity};
use serenity::all::CreateEmbed;
use std::fmt;
use tracing::{error, warn};
use crate::{Data, Result, Error};


pub async fn handler(
    _ctx: &serenity::Context,
    event: &serenity::FullEvent,
    _framework: poise::FrameworkContext<'_, Data, Error>,
    _data: &Data
) -> std::result::Result<(), Error> {
    match event {
        _ => {}
    }

    Ok(())
}

pub async fn on_error<U, E: std::fmt::Display + std::fmt::Debug>(
    e: poise::FrameworkError<'_, U, E>
) -> Result<()> {
    match e {
        FrameworkError::Setup { error, .. } => {
            eprintln!("Error in user data setup: {:#?}", error);
        }
        FrameworkError::EventHandler { error, event, .. } => error!(
            "User event event handler encountered an error on {} event: {}",
            event.snake_case_name(),
            error
        ),
        FrameworkError::Command { ctx, error, .. } => {
            let error = error.to_string();
            eprintln!("An error occured in a command: {}", error);
            dispatch_error(ctx, error).await?;
        }
        FrameworkError::SubcommandRequired { ctx } => {
            let subcommands = ctx
                .command()
                .subcommands
                .iter()
                .map(|s| &*s.name)
                .collect::<Vec<_>>();
            let response = format!(
                "You must specify one of the following subcommands: {}",
                subcommands.join(", ")
            );
            dispatch_error(ctx, response).await?;
        }
        // payload: _
        FrameworkError::CommandPanic { ctx, .. } => {
            // Not showing the payload to the user because it may contain sensitive info
            dispatch_error(ctx, e.to_string()).await?;
        }
        FrameworkError::ArgumentParse { ctx, input, error, .. } => {
            // If we caught an argument parse error, give a helpful error message with the
            // command explanation if available
            let usage = match &ctx.command().help_text {
                Some(help_text) => &**help_text,
                None => "Please check the help menu for usage information",
            };
            let response = if let Some(input) = input {
                format!(
                    "**Cannot parse `{}` as argument: {}**\n{}",
                    input, error, usage
                )
            } else {
                format!("**{}**\n{}", error, usage)
            };
            dispatch_error(ctx, response).await?;
        }
        FrameworkError::CommandStructureMismatch { ctx, description, .. } => {
            error!(
                "Error: failed to deserialize interaction arguments for `/{}`: {}",
                ctx.command.name,
                description,
            );
        }
        FrameworkError::CommandCheckFailed { ctx, error, .. } => {
            let error = format!(
                "A command check failed in command {} for user {}: {error:?}",
                ctx.command().name,
                ctx.author().name
            );
            error!("{}", &error);
            dispatch_error(ctx, error).await?;
        }
        FrameworkError::CooldownHit {
            remaining_cooldown,
            ctx,
            ..
        } => {
            let msg = format!(
                "You're too fast. Please wait {} seconds before retrying",
                remaining_cooldown.as_secs()
            );
            dispatch_error(ctx, msg).await?;
        }
        FrameworkError::MissingBotPermissions {
            missing_permissions,
            ctx,
            ..
        } => {
            let msg = format!(
                "Command cannot be executed because the bot is lacking permissions: {}",
                missing_permissions,
            );
            dispatch_error(ctx, msg).await?;
        }
        FrameworkError::MissingUserPermissions {
            missing_permissions,
            ctx,
            ..
        } => {
            let response = if let Some(missing_permissions) = missing_permissions {
                format!(
                    "You're lacking permissions for `{}{}`: {missing_permissions}",
                    ctx.prefix(),
                    ctx.command().name
                )
            } else {
                format!(
                    "You may be lacking permissions for `{}{}`. Not executing for safety",
                    ctx.prefix(),
                    ctx.command().name,
                )
            };
            dispatch_error(ctx, response).await?;
        }
        FrameworkError::NotAnOwner { ctx, .. } => {
            let response = "Only bot owners can call this command";
            dispatch_error(ctx, response).await?;
        }
        FrameworkError::GuildOnly { ctx, .. } => {
            let response = "You cannot run this command in DMs.";
            dispatch_error(ctx, response).await?;
        }
        FrameworkError::DmOnly { ctx, ..} => {
            let response = "You cannot run this command outside DMs.";
            dispatch_error(ctx, response).await?;
        }
        FrameworkError::NsfwOnly { ctx, .. } => {
            let response = "You cannot run this command outside NSFW channels.";
            dispatch_error(ctx, response).await?;
        }
        FrameworkError::DynamicPrefix { error, msg, .. } => {
            error!(
                "Dynamic prefix failed for message {:?}: {error}",
                msg.content
            );
        }
        FrameworkError::UnknownCommand {msg_content, prefix, ..} => {
            warn!(
                "Recognized prefix `{prefix}`, but didn't recognize command name in `{msg_content}`"
            );
        }
        FrameworkError::UnknownInteraction { interaction, .. } => {
            warn!("received unknown interaction \"{}\"", interaction.data.name);
        }
        FrameworkError::__NonExhaustive(unreachable) => match unreachable {},
    }

    Ok(())
}



pub async fn command_mention(ctx: &crate::Context<'_>) -> String {
    let mut name = String::new();

    match ctx {
        poise::Context::Application(ctx) => {
            for parent_command in ctx.parent_commands {
                name += &parent_command.name;
                name += " ";
            }
            name += &ctx.command.name;
            let id = &ctx.interaction.data.id;

            format!("</{name}:{id}>")
        },
        poise::Context::Prefix(_) => unreachable!("The `Prefix command` unable to mention!"),
    }.into()
}




async fn dispatch_embed<U, E: fmt::Display + fmt::Debug>(
    ctx: poise::Context<'_, U, E>,
    embed: CreateEmbed
) -> Result<()> {
    ctx.send(CreateReply::default()
        .embed(embed)
        .ephemeral(true)
    ).await?;

    Ok(())
}

async fn dispatch_error<U, E: fmt::Display + fmt::Debug>(
    ctx: poise::Context<'_, U, E>,
    msg: impl Into<String>
) -> Result<()> {
    let embed = CreateEmbed::new()
        .description(msg.into())
        .color(utils::color::FAIL);
    dispatch_embed(ctx, embed).await?;

    Ok(())
}
