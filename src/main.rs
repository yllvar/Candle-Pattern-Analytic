mod candle;
mod config;
mod connector;
mod engine;
mod indicators;
mod logging;
mod patterns;

use anyhow::Result;
use clap::Parser;
use connector::BinanceConnector;
use engine::SignalEngine;
use tokio::sync::mpsc;
use tracing::info;

#[derive(Parser, Debug)]
#[command(author, version, about, long_about = None)]
struct Args {
    /// Enable verbose logging
    #[arg(short, long)]
    verbose: bool,
}

#[tokio::main]
async fn main() -> Result<()> {
    // Parse CLI arguments
    let _args = Args::parse();

    // Initialize logging
    logging::init_logging()?;

    info!("🚀 Rust Quant CLI starting...");
    info!("Monitoring symbols: {:?}", config::SYMBOLS);
    info!("Interval: {}", config::INTERVAL);
    info!("Signal threshold: {}", config::SIGNAL_SCORE_THRESHOLD);

    // Create channel for candle data
    let (tx, mut rx) = mpsc::unbounded_channel();

    // Initialize signal engine
    let symbols: Vec<String> = config::SYMBOLS.iter().map(|s| s.to_string()).collect();
    let mut engine = SignalEngine::new(symbols.clone());

    // Spawn WebSocket connector task
    let connector = BinanceConnector::new(symbols);
    let ws_handle = tokio::spawn(async move {
        if let Err(e) = connector.start(tx).await {
            tracing::error!("WebSocket connector error: {}", e);
        }
    });

    // Spawn signal processing task
    let engine_handle = tokio::spawn(async move {
        info!("Signal engine started");
        while let Some(candle) = rx.recv().await {
            engine.process_candle(candle);
        }
        info!("Signal engine stopped");
    });

    // Wait for tasks to complete
    tokio::select! {
        _ = ws_handle => {
            info!("WebSocket task completed");
        }
        _ = engine_handle => {
            info!("Engine task completed");
        }
        _ = tokio::signal::ctrl_c() => {
            info!("Received shutdown signal");
        }
    }

    info!("Shutting down...");
    Ok(())
}
