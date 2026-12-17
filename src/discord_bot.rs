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
        let guild_members: Vec<serenity::all::Member>;  // list of all guild members
        let message_history: Vec<serenity::all::Message>; // chat message history, contains minimum 1 and up to CONTEXT_MESSAGES number of entries
        let reply: String; // llm reply


        log::debug!("--------------------------------------------------");
        log::debug!("Received a message.\n{msg:#?}");

        match ctx.http.get_current_user().await // retrieve own bot user data
        {
            Ok(o) => discord_bot_user = o,
            Err(e) =>
            {
                log::error!("Retrieving own bot user data failed with: {e}\nUnable to determine if messages mention bot.");
                return;
            }
        }

        if msg.author.id == discord_bot_user.id // if bot itself is message author: ignore message
        {
            log::debug!("Bot user itself is the author. Ignoring message.");
            return;
        }
        if msg.mentions.iter().any(|u| u.id == discord_bot_user.id) == false // if bot has not been mentioned anywhere explicitly (@role or @everyone don't trigger): ignore message
        {
            log::debug!("Bot user has not been mentioned. Ignoring message.");
            return;
        }
        if log::log_enabled!(log::Level::Debug) == false
        {
            log::info!("--------------------------------------------------");
            log::info!("Received a message.\n\"{}\"", msg.content);
        }


        match msg.channel_id.messages(&ctx, serenity::all::GetMessages::new().limit(self.config.CONTEXT_MESSAGES)).await // retrieve message history up to CONTEXT_MESSAGES number of entries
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

        match msg.guild_id
        {
            Some(s) => guild_members = s.members(&ctx, None, None).await.unwrap_or_default(), // download all guild members once
            None => guild_members = vec![],
        }
        log::info!("Retrieved guild members.");


        let typing = msg.channel_id.start_typing(&ctx.http); // set typing status as loading screen
        match prompt
        (
            self.config.OPENWEBUI_URL.as_str(),
            self.config.MODEL.as_deref().unwrap_or_default(),
            self.config.OPENWEBUI_TOKEN.as_str(),
            self.config.SYSTEM_PROMPT.as_deref().unwrap_or_default(),
            &discord_bot_user,
            &guild_members,
            &message_history,
            self.config.WEB_SEARCH.unwrap_or_default()).await // prompt llm, reformat messages each into 1 string with only necessary information
        {
            Ok(o) => reply = o,
            Err(e) =>
            {
                log::error!("Prompting \"{}\", model \"{}\" failed with: {e}", self.config.OPENWEBUI_URL, self.config.MODEL.as_ref().unwrap_or(&"[default model]".to_owned()));
                return;
            }
        }
        log::info!("Received LLM reply.\n\"{reply}\"");
        typing.stop(); // stop typing because messages come now, otherwise typing is displayed again after messages are sent

        log::info!("Forwarding LLM reply to discord..."); // log at beginning, because sending message will trigger further debug messages and then runs get intertwined
        let mut buffer = "".to_owned();
        for g in reply.graphemes(true) // forward reply in 2000 B chunks to discord
        {
            if 2000 < buffer.len() + g.len() // if adding next grapheme would bust limit
            {
                msg.channel_id.say(&ctx, buffer).await.unwrap(); // send current part
                buffer = "".to_owned();
            }
            buffer.push_str(g);
        }
        if buffer.is_empty() == false {msg.channel_id.say(&ctx, buffer).await.unwrap();} // send last part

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
/// - `discord_bot_user`: own discord id to determine mark own messages with role "assistant"
/// - `guild_members`: list of all guild members to add author nicknames
/// - `messages`: chat message history to send
/// - `web_search`: search the web before answering
///
/// # Returns
/// - LLM reply or error
async fn prompt(url: &str, model: &str, token: &str, system_prompt: &str, discord_bot_user: &serenity::all::CurrentUser, guild_members: &Vec<serenity::all::Member>, message_history: &Vec<serenity::all::Message>, web_search: bool) -> Result<String, PromptError>
{
    let mut payload: Vec<serde_json::Value> = vec![]; // prompt payload, contains system prompt and messages with author name and content


    let mut guild_member_list = vec![]; // list of all guild users to send as header message, so bot also knows people who have not written within context window
    for guild_member in guild_members
    {
        guild_member_list.push(format!("{} {} ({})", guild_member.user.id, guild_member.user.name, guild_member.nick.as_deref().unwrap_or_default()));
    }
    let message_content = format!("{system_prompt}\n\n# User List\n\nThis is a list of all users in the following format: user_id user_name (user_nickname)\n\n{}", guild_member_list.join("\n"));
    payload.push(serde_json::json!({"role": "system", "content": message_content})); // add guild member list
    log::debug!("SYSTEM    | {message_content}");

    for message in message_history // append messages
    {
        let user_nickname;
        match guild_members.iter().find(|m| m.user.id == message.author.id) // find guild member with same id as message author
        {
            Some(s) => user_nickname = s.nick.clone().unwrap_or_default(), // get guild nickname
            None => user_nickname = "".to_owned(),
        }

        let message_content = format!("[{}] {} {} ({}): {}", message.timestamp, message.author.id, message.author.name, user_nickname, message.content);
        if message.author.id == discord_bot_user.id // if message is from bot:
        {
            payload.push(serde_json::json!({"role": "assistant", "content": message_content})); // mark as assistant message
            log::debug!("ASSISTANT | {message_content}");
        }
        else // if message is from user:
        {
            payload.push(serde_json::json!({"role": "user", "content": message_content})); // mark as usual message
            log::debug!("USER      | {message_content}");
        }

    }


    let r = reqwest::Client::new()
        .post(url)
        .bearer_auth(token)
        .json(&serde_json::json!({
            "features": {"web_search": web_search},
            "messages": payload,
            "model": model,
            "params": {"function_calling": "legacy"},
        }))
        .send().await?
        .json::<serde_json::Value>().await?;
    log::debug!("{r:#?}"); // TODO Anwort beschwert sich über zu kleine Kontextgröße? Opencode vermutet auch evt. Fehler bei Suchengine


    return Ok(r["choices"][0]["message"]["content"].as_str().unwrap_or_default().to_owned()); // retrieve only reply content, dont call to_string because it would reserialise the values as string, showing "" around the message and the newlines as \n and so on
}