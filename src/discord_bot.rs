// Copyright (c) 2026 9FS, all rights reserved. Subject to the MIT licence in `licence.md`.
use async_openai::traits::RequestOptionsBuilder;
use unicode_segmentation::UnicodeSegmentation;
use crate::config::*;
use crate::error::*;


pub struct DiscordBot
{
    config: Config, // holds config
    openai_client: async_openai::Client<async_openai::config::OpenAIConfig>, // holds client to openai api
}

impl DiscordBot
{
    pub fn new(config: Config, openai_client: async_openai::Client<async_openai::config::OpenAIConfig>) -> Self
    {
        return DiscordBot {config, openai_client};
    }
}

#[serenity::async_trait]
impl serenity::all::EventHandler for DiscordBot
{
    /// # Summary
    /// Triggers at every discord message. Filters first that Klaus has been pinged, then sends the last CONTEXT_MESSAGES number of messages of the channel, including the message containing the ping, to OPENAI_URL, and finally forwards the reply to the discord channel.
    ///
    /// # Arguments
    /// - `ctx`: context around the message
    /// - `msg`: discord message that triggered this function
    async fn message(&self, ctx: serenity::prelude::Context, msg: serenity::model::channel::Message)
    {
        let discord_bot_user: serenity::all::CurrentUser; // discord id
        let message_history: Vec<serenity::all::Message>; // chat message history, contains minimum 1 and up to CONTEXT_MESSAGES number of entries
        let mut prompt_messages: Vec<async_openai::types::chat::ChatCompletionRequestMessage> = vec![]; // messages actually used as prompt, contains system prompt, list of all users and chat history, all relevant properties of message in 1 string
        let replies: Vec<String>; // llm reply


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

        let guild_members;
        match msg.guild_id
        {
            Some(s) => guild_members = s.members(&ctx, None, None).await.unwrap_or_default(), // download all guild members once
            None => guild_members = vec![],
        }
        let mut guild_member_list = vec![]; // list of all guild users to send as header message, so bot also knows people who have not writte within context window
        for guild_member in &guild_members
        {
            guild_member_list.push(format!("{} {} ({})", guild_member.user.id, guild_member.user.name, guild_member.nick.as_deref().unwrap_or_default()));
        }
        log::info!("Retrieved guild members.");


        prompt_messages.push(async_openai::types::chat::ChatCompletionRequestSystemMessage::from(self.config.SYSTEM_PROMPT.as_deref().unwrap_or_default()).into()); // add configured system prompt
        let message_content = format!("This is a list of all users in the following format: user_id user_name (user_nickname)\n{}", guild_member_list.join("\n"));
        prompt_messages.push(async_openai::types::chat::ChatCompletionRequestUserMessage::from(message_content.clone()).into()); // add guild member list
        log::debug!("SYSTEM    | [...]\nSYSTEM    | {message_content}");

        for message in &message_history
        {
            let user_nickname;
            match guild_members.iter().find(|m| m.user.id == message.author.id) // find guild member with same id as message author
            {
                Some(s) => user_nickname = s.nick.clone().unwrap_or_default(), // get guild nickname
                None => user_nickname = "".to_owned(),
            }
            let message_content = format!("[{}] {} {} ({}): {}", message.timestamp, message.author.id, message.author.name, user_nickname, message.content); // build prompt message
            if message.author.id == discord_bot_user.id // if message is from bot:
            {
                prompt_messages.push(async_openai::types::chat::ChatCompletionRequestAssistantMessage::from(message_content.clone()).into()); // mark as assistant message
                log::debug!("ASSISTANT | {message_content}");
            }
            else // if message is from user:
            {
                prompt_messages.push(async_openai::types::chat::ChatCompletionRequestUserMessage::from(message_content.clone()).into()); // mark as usual message
                log::debug!("USER      | {message_content}");
            }
        }

        let typing = msg.channel_id.start_typing(&ctx.http); // set typing status as loading screen
        match prompt(&self.openai_client, &self.config.MODEL, self.config.INTERNET_SEARCH.unwrap_or_default(), prompt_messages).await // prompt llm, reformat messages each into 1 string with only necessary information
        {
            Ok(o) => replies = o,
            Err(e) =>
            {
                log::error!("Prompting \"{}\", model \"{}\" failed with: {e}", self.config.OPENAI_URL, self.config.MODEL);
                return;
            }
        }
        typing.stop(); // stop typing because messages come now, otherwise typing is displayed again after messages are sent

        if replies.len() == 1 {log::info!("Forwarding LLM reply to discord...");} // log at beginning, because sending message will trigger further debug messages and then runs get intertwined
        else {log::info!("Forwarding LLM replies to discord...");}
        for reply in replies
        {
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
        }

        return;
    }
}


/// # Summary
/// Prompts a LLM at `openai_client` with `messages` and returns its replies.
///
/// # Arguments
/// - `openai_client`: Client to an OpenAI comptible API.
/// - `model`: Which model in the backend to use. Pass `None` or `""` to use the default model.
/// - `internet_search`: Whether to search the internet or not.
/// - `messages`: Message history to send for prompt. Expects to include system prompt and user messages, and within user message content expects timestamp, author, content and so on to be hardcoded together and parsed from LLM with the system prompt.
///
/// # Returns
/// - LLM reply or error
async fn prompt(openai_client: &async_openai::Client<async_openai::config::OpenAIConfig>, model: &str, internet_search: bool, messages: Vec<async_openai::types::chat::ChatCompletionRequestMessage>) -> Result<Vec<String>, PromptError>
{
    let mut replies: Vec<String> = vec![]; // replies to return, can be more than 1 if configured


    let mut request = async_openai::types::chat::CreateChatCompletionRequestArgs::default();
    request.model(model);
    if internet_search // enable internet search
    {
        request.web_search_options(async_openai::types::chat::WebSearchOptions::default());
    }
    request.messages(messages); // set system prompt and message history
    let request = request.build()?;

    let r = openai_client
        .chat()
        .query(&vec![("limit", 10)])?
        .create(request)
        .await?;
    if r.choices.len() == 1 {log::info!("Received 1 LLM reply.");}
    else {log::info!("Received {} LLM replies.", r.choices.len());}

    for choice in r.choices
    {
        log::info!("\"{}\"", choice.message.content.as_deref().unwrap_or_else(|| "None"));
        replies.push(choice.message.content.unwrap_or_else(|| "None".to_owned())); // append reply
        if choice.finish_reason != Some(async_openai::types::chat::FinishReason::Stop) // if reply generation finished with unusual reason: warn
        {
            log::warn!("Reply finished here with reason: {}", choice.finish_reason.map_or_else(|| "None".to_owned(), |s| format!("{s:?}")));
            replies.push(format!("`Reply finished here with reason: {}`\n", choice.finish_reason.map_or_else(|| "None".to_owned(), |s| format!("{s:?}"))));
        }
    }

    return Ok(replies);
}