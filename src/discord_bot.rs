// Copyright (c) 2026 9FS, all rights reserved. Subject to the MIT licence in `licence.md`.
use unicode_segmentation::UnicodeSegmentation;
use crate::config::*;
use crate::error::*;


pub struct DiscordBot
{
    config: Config, // holds config
}

impl DiscordBot
{
    pub fn new(config: Config) -> Self
    {
        return DiscordBot {config};
    }
}

#[serenity::async_trait]
impl serenity::all::EventHandler for DiscordBot
{
    /// # Summary
    /// Triggers at every discord message. Filters first that Klaus has been pinged, then sends the last CONTEXT_MESSAGES number of messages of the channel, including the message containing the ping, to OPENWEBUI_URL, and finally forwards the reply to the discord channel.
    ///
    /// # Arguments
    /// - `ctx`: context around the message
    /// - `msg`: discord message that triggered this function
    async fn message(&self, ctx: serenity::prelude::Context, msg: serenity::model::channel::Message)
    {
        let discord_bot_user: serenity::all::CurrentUser; // discord id
        let message_history: Vec<serenity::all::Message>; // chat message history, contains minimum 1 and up to CONTEXT_MESSAGES number of entries
        let reply: String; // llm reply


        log::info!("--------------------------------------------------");
        log::debug!("Received message:\n{msg:#?}");

        match ctx.http.get_current_user().await // retrieve own bot user data
        {
            Ok(o) => discord_bot_user = o,
            Err(e) =>
            {
                log::error!("Retrieving own bot user data failed with: {e}\nUnable to determine if messages mention bot.");
                return;
            }
        }

        if msg.mentions.iter().any(|u| u.id == discord_bot_user.id) == false // if bot has not been mentioned anywhere explicitly (@role or @everyone don't trigger): ignore message
        {
            log::debug!("Bot user has not been mentioned. Ignoring message.");
            return;
        }
        if msg.author.id == discord_bot_user.id // if bot mentions itself for some reason: ignore message
        {
            log::debug!("Bot user has been mentioned by itself. Ignoring message.");
            return;
        }
        log::info!("Received message:\n{}", msg.content);


        match msg.channel_id.messages(&ctx.http, serenity::all::GetMessages::new().limit(self.config.CONTEXT_MESSAGES)).await // retrieve message history up to CONTEXT_MESSAGES number of entries
        {
            Ok(mut o) =>
            {
                o.reverse(); // reverse new->old to old->new
                message_history = o;
            }
            Err(e) =>
            {
                log::warn!("Retrieving message history failed with: {e}\nProceeding with current message only.");
                message_history = vec![msg.clone()];
            }
        }
        log::info!("Retrieved message history.");
        log::debug!("{:?}", message_history.iter().map(|m| m.content.as_str()).collect::<Vec<&str>>());

        let typing = msg.channel_id.start_typing(&ctx.http); // set typing status as loading screen
        match prompt(self.config.OPENWEBUI_URL.clone(), self.config.MODEL.clone(), self.config.OPENWEBUI_TOKEN.clone(), self.config.SYSTEM_PROMPT.clone(), message_history.iter().map(|m| (m.author.name.clone(), m.content.clone())).collect()).await // prompt llm, reformat messages to only include author name and content
        {
            Ok(o) => reply = o,
            Err(e) =>
            {
                log::error!("Prompting \"{}\", model \"{}\" failed with: {e}", self.config.OPENWEBUI_URL, self.config.MODEL.as_ref().unwrap_or(&"[default model]".to_owned()));
                return;
            }
        }
        log::info!("Received reply.");
        log::debug!("{reply}");
        typing.stop(); // stop typing because messages come now, otherwise typing is displayed again after messages are sent

        let mut buffer = "".to_owned();
        for g in reply.graphemes(true) // forward reply in 2000 B chunks to discord
        {
            if 2000 < buffer.len() + g.len() // if adding next grapheme would bust limit
            {
                msg.channel_id.say(&ctx.http, buffer).await.unwrap(); // send current part
                buffer = "".to_owned();
            }
            buffer.push_str(g);
        }
        if buffer.is_empty() == false {msg.channel_id.say(&ctx.http, buffer).await.unwrap();} // send last part
        log::info!("Forwarded reply to discord.");

        return;
    }
}


/// # Summary
/// Prompts a LLM at OPENWEBUI_URL with `messages` and returns its reply.
///
/// # Arguments
/// - `url`: exact chat completion endpoint
/// - `model`: which model in the backend to use, pass None or empty value for default model
/// - `token`: backend token for authentication
/// - `system_prompt`: system prompt to set general model behaviour
/// - `messages`: message history to send for prompt, expects pairs of author name and message content
///
/// # Returns
/// - LLM reply or error
async fn prompt(url: String, model: Option<String>, token: String, system_prompt: Option<String>, messages: Vec<(String, String)>) -> Result<String, PromptError>
{
    let mut payload: Vec<serde_json::Value>; // prompt payload, contains system prompt and messages with author name and content


    payload = vec![serde_json::json!({"role": "system", "content": system_prompt.unwrap_or_default()})]; // system prompt
    payload.extend(messages.iter().map(|(a, c)| serde_json::json!({"role": "user", "name": a, "content": c}))); // append messages


    let r = reqwest::Client::new()
        .post(url)
        .bearer_auth(token)
        .json(&serde_json::json!({
            "model": model.unwrap_or_default(),
            "messages": payload,
        }))
        .send().await?
        .json::<serde_json::Value>().await?;


    return Ok(r["choices"][0]["message"]["content"].as_str().unwrap_or_default().to_owned()); // retrieve only reply content, dont call to_string because it would reserialise the values as string, showing "" around the message and the newlines as \n and so on
}