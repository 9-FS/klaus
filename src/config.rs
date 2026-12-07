// Copyright (c) 2026 9FS, all rights reserved. Subject to the MIT licence in `licence.md`.


/// # Summary
/// Collection of settings making up the configuration of the application.
#[derive(Clone, Debug, Eq, PartialEq, serde::Deserialize, serde::Serialize)]
#[allow(non_snake_case)]
pub struct Config
{
    pub CONTEXT_MESSAGES: u8,
    pub DEBUG: Option<bool>, // debug mode?
    pub DISCORD_BOT_TOKEN: String,
    pub MODEL: Option<String>,
    pub OPENWEBUI_TOKEN: String,
    pub OPENWEBUI_URL: String,
    pub SYSTEM_PROMPT: Option<String>
}

impl Default for Config
{
    fn default() -> Self
    {
        Self
        {
            CONTEXT_MESSAGES: 10,
            DEBUG: None, // no entry in default config, defaults to false
            DISCORD_BOT_TOKEN: "".to_owned(),
            MODEL: Some("".to_owned()),
            OPENWEBUI_TOKEN: "".to_owned(),
            OPENWEBUI_URL: "http://localhost:3000/api/chat/completions".to_owned(),
            SYSTEM_PROMPT: Some("".to_owned()),
        }
    }
}