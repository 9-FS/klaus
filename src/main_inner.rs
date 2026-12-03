// Copyright (c) 2025 구FS, all rights reserved. Subject to the MIT licence in `licence.md`.
use crate::config::*;
use crate::connect_to_db::*;
use crate::error::*;


pub fn main_inner(config: Config) -> Result<(), Error>
{
    const DB_URL: &str = "./db/db.sqlite"; // database url, usually local filepath
    const DB_MIGRATIONS_DIR: include_dir::Dir = include_dir::include_dir!("./db_migrations/"); // database migrations directory
    const DB_MIGRATIONS_VERSION: usize = 1;
    let db: r2d2::Pool<r2d2_sqlite::SqliteConnectionManager>; // database connection pool


    db = connect_to_db(DB_URL,  &DB_MIGRATIONS_DIR, DB_MIGRATIONS_VERSION)?; // connect to database


    // code here

    return Ok(());
}