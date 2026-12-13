// Copyright (c) 2026 9FS, all rights reserved. Subject to the MIT licence in `licence.md`.
use crate::config::*;
use crate::discord_bot::*;
use crate::error::*;


pub async fn main_inner(config: Config) -> Result<(), Error>
{
    let mut discord_bot: serenity::Client; // discord bot
    let openai_client: async_openai::Client<async_openai::config::OpenAIConfig>; // client to open ai api


    openai_client = async_openai::Client::with_config(async_openai::config::OpenAIConfig::new()
        .with_api_base(config.OPENAI_URL.clone())
        .with_api_key(config.OPENAI_TOKEN.clone()));

    match serenity::Client::builder(&config.DISCORD_BOT_TOKEN, serenity::all::GatewayIntents::default() | serenity::all::GatewayIntents::MESSAGE_CONTENT | serenity::all::GatewayIntents::GUILD_MEMBERS)
        .event_handler(DiscordBot::new(config.clone(), openai_client))
        .await
    {
        Ok(o) => discord_bot = o, // created discord bot successfully
        Err(e) => {return Err(Error::SettingInvalid {name: "DISCORD_BOT_TOKEN".to_owned(), value: config.DISCORD_BOT_TOKEN, reason: e.to_string()});} // creating discord bot failed
    }


    discord_bot.start().await?; // start discord bot

    return Ok(());
}