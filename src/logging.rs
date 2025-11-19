use anyhow::Result;
use std::fs;
use tracing_subscriber::{fmt, layer::SubscriberExt, util::SubscriberInitExt, EnvFilter};

/// Initialize logging with dual output:
/// - Human-readable logs to stdout
/// - JSON logs to ./logs/app.log
pub fn init_logging() -> Result<()> {
    // Create logs directory if it doesn't exist
    fs::create_dir_all("./logs")?;

    // Create file appender for JSON logs
    let file = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open("./logs/app.log")?;

    // JSON layer for file output
    let json_layer = fmt::layer()
        .json()
        .with_writer(move || file.try_clone().expect("Failed to clone file handle"));

    // Human-readable layer for stdout
    let stdout_layer = fmt::layer()
        .with_target(false)
        .with_thread_ids(false)
        .with_line_number(false)
        .compact();

    // Environment filter (default to info level)
    let env_filter = EnvFilter::try_from_default_env()
        .unwrap_or_else(|_| EnvFilter::new("info"));

    // Combine layers
    tracing_subscriber::registry()
        .with(env_filter)
        .with(stdout_layer)
        .with(json_layer)
        .init();

    Ok(())
}
