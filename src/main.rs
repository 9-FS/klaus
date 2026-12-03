// Copyright (c) 2025 구FS, all rights reserved. Subject to the MIT licence in `licence.md`.
mod config;
use config::*;
mod connect_to_db;
mod error;
mod main_inner;
use main_inner::*;


fn main() -> std::process::ExitCode
{
    // let mut crate_logging_level: std::collections::HashMap<String, log::Level> = std::collections::HashMap::new(); // logging level for individual crates
    let config: Config; // config, contains settings
    let exit_code: std::process::ExitCode; // exit code to return up
    let f: scaler::Formatter = scaler::Formatter::new();
    let start_dt: chrono::DateTime<chrono::Utc> = chrono::Utc::now(); // start of program datetime, for measuring runtime
    let stop_dt: chrono::DateTime<chrono::Utc>; // end of program datetime
    // let tokio_rt: tokio::runtime::Runtime = tokio::runtime::Runtime::new().expect("Creating tokio runtime failed."); // async runtime


    std::panic::set_hook(Box::new(|panic_info: &std::panic::PanicHookInfo| // override panic behaviour
    {
        log::error!("{}", panic_info); // log panic source and reason
        log::error!("{}", std::backtrace::Backtrace::capture()); // log backtrace
    }));

    match load_config::load_config // load config
    (
        vec!
        [
            load_config::Source::Env,
            load_config::Source::File(load_config::SourceFile::Toml("./config/.env".to_string())),
            // load_config::Source::File(load_config::SourceFile::Yaml("./config/config.yaml".to_string())),
            // load_config::Source::File(load_config::SourceFile::Json("./config/config.json".to_string())),
            // load_config::Source::ConfigDefault,
        ],
        Some(load_config::SourceFile::Toml("./config/.env".to_string())),
    )
    {
        Ok(o) => config = o, // loaded config successfully
        Err(e) => // loading config failed
        {
            setup_logging::setup_logging(log::Level::Info, None, "./log/%Y-%m-%d.log"); // setup logging with default settings to log error
            match e
            {
                load_config::Error::CreatedDefaultFile {..} => log::info!("{e}"), // if default file created successfully: log as info
                _ => log::error!("{e}"),
            }
            return std::process::ExitCode::FAILURE;
        }
    }

    // crate_logging_level.insert("".to_owned(), log::Level::Warn); // shut up
    if config.DEBUG.unwrap_or(false) // setup logging, if DEBUG unset default to false
    {
        setup_logging::setup_logging(log::Level::Debug, None, "./log/%Y-%m-%dT%H_%M.log");
    }
    else
    {
        setup_logging::setup_logging(log::Level::Info, None, "./log/%Y-%m-%d.log");
    }

    log::debug!("Loaded {config:?}."); // log loaded config


    exit_code = match std::panic::catch_unwind(|| main_inner(config)) // execute main_inner, catch panic
    // exit_code = match std::panic::catch_unwind(|| tokio_rt.block_on(main_inner(config.clone()))) // execute main_inner, catch panic
    {
        Ok(result) => // no panic
        {
            match result
            {
                Ok(()) => std::process::ExitCode::SUCCESS, // program executed successfully
                Err(e) => // program failed in a controlled manner
                {
                    log::error!("{e}"); // log error
                    std::process::ExitCode::FAILURE
                },
            }
        }
        Err(_) => std::process::ExitCode::FAILURE, // program crashed with panic, dis not good
    };
    stop_dt = chrono::Utc::now(); // measure program end datetime
    if exit_code == std::process::ExitCode::SUCCESS {log::info!("Program exited after {}s.", f.format((stop_dt - start_dt).as_seconds_f64()));} // program duration on success
    else {log::error!("Program exited after {}s.", f.format((stop_dt - start_dt).as_seconds_f64()));} // program duration on failure

    return exit_code;
}