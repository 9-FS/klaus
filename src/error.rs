// Copyright (c) 2025 구FS, all rights reserved. Subject to the MIT licence in `licence.md`.


#[derive(Debug, thiserror::Error)]
pub enum ConnectToDbError
{
    #[error("Connecting to database failed with: {0}")]
    R2d2(#[from] r2d2::Error),

    #[error("Running database migrations failed with: {0}")]
    RusqliteMigration(#[from] rusqlite_migration::Error),
}


#[derive(Debug, thiserror::Error)]
pub enum Error
{
    #[error("{0}")]
    ConnectToDb(#[from] ConnectToDbError),

    #[error("Disconnecting from database failed with: {0}")]
    Rusqlite(#[from] rusqlite::Error),
}