// Copyright (c) 2026 9FS, all rights reserved. Subject to the MIT licence in `licence.md`.


#[derive(Debug, thiserror::Error)]
pub enum Error
{
    #[error("Setting {name} has invalid value \"{value}\", reason: {reason}")]
    SettingInvalid {name: String, value: String, reason: String},

    #[error("Starting discord bot failed with: {0}")]
    Serenity(#[from] serenity::Error),
}


#[derive(Debug, thiserror::Error)]
pub enum PromptError
{
    #[error("Prompting failed with: {0}")]
    OpenAIError (#[from] async_openai::error::OpenAIError),
}