mod commands;

mod data;
mod event;


pub mod prelude {
    pub use crate::event::command_mention;
    pub use itertools::Itertools as _;
    pub use poise::serenity_prelude as serenity;
    // pub use discord_util::*;
    pub use poise::CreateReply;
    pub use serenity::{Mentionable, 
        User, UserId,
        CreateEmbed
    };
}

pub type Context<'a> = poise::Context<'a, crate::Data, errors::Error>;
pub type Result<T> = std::result::Result<T, errors::Error>;
pub use crate::data::Data;
pub use errors::Error;


use tracing::{warn, error};
use std::env;
use prelude::{
    serenity
};


#[tokio::main]
async fn main() -> anyhow::Result<()> {
    unsafe {
        env::set_var("RUST_LOG", "WARN");
    }

    if cfg!(debug_assertions) {
        warn!("running in DEBUG mode.")
    }

    if let Err(why) = dotenvy::dotenv() {
        error!("Unable to find .env:\n\t{why:#?}")
    }


    let commands: Vec<poise::Command<Data, errors::Error>> = vec![

    ];

    let framework = poise::Framework::builder()
        .options(poise::FrameworkOptions {
            commands,
            event_handler: |_ctx, event, _framework, _data| {
                Box::pin(event::handler(_ctx, event, _framework, _data))
            },
            on_error: |e: poise::FrameworkError<'_, Data, errors::Error>| {
                Box::pin(async move {event::on_error(e).await.unwrap()})
            },
            // on_error: |e: poise::FrameworkError<'_, Data, errors::Error>| {
            //     Box::pin(async move {
            //         event::on_error(e).await.unwrap()
            //     })
            // },
            ..Default::default()
        })
        .setup(move |ctx, _ready, framework| {
            Box::pin(async move {
                poise::builtins::register_globally(ctx, &framework.options().commands).await?;

                Ok(Data {})
            })
        })
        .build();

    let token = env::var("DISCORD_TOKEN").expect("Unable to find `DISCORD_TOKEN` enviroment variable.");
    let intents = serenity::GatewayIntents::all();
    let mut client = serenity::ClientBuilder::new(token, intents)
        .framework(framework)
        .await?;
    if let Err(why) = client.start_autosharded().await {
        error!("Client Error:\n\t{why:#?}");
    }

    Ok(())
}
