use crate::candle::Candle;
use crate::config::{INTERVAL, RECONNECT_INITIAL_DELAY_MS, RECONNECT_MAX_DELAY_MS, RECONNECT_MULTIPLIER};
use anyhow::{Context, Result};
use chrono::DateTime;
use futures::StreamExt;
use serde::Deserialize;

use tokio::sync::mpsc;
use tokio_tungstenite::{connect_async, tungstenite::Message};
use tracing::{error, info, warn};

pub struct BinanceConnector {
    symbols: Vec<String>,
}

#[derive(Debug, Deserialize)]
#[allow(dead_code)]
struct KlineEventWrapper {
    #[serde(rename = "e")]
    event_type: String,
    #[serde(rename = "E")]
    event_time: i64,
    #[serde(rename = "s")]
    symbol: String,
    #[serde(rename = "k")]
    kline: KlineData,
}

#[derive(Debug, Deserialize)]
#[allow(dead_code)]
struct KlineData {
    #[serde(rename = "t")]
    start_time: i64,
    #[serde(rename = "T")]
    end_time: i64,
    #[serde(rename = "s")]
    symbol: String,
    #[serde(rename = "i")]
    interval: String,
    #[serde(rename = "o")]
    open: String,
    #[serde(rename = "h")]
    high: String,
    #[serde(rename = "l")]
    low: String,
    #[serde(rename = "c")]
    close: String,
    #[serde(rename = "v")]
    volume: String,
    #[serde(rename = "x")]
    is_closed: bool,
}

impl BinanceConnector {
    pub fn new(symbols: Vec<String>) -> Self {
        Self { symbols }
    }

    /// Start WebSocket connection and stream candles
    pub async fn start(&self, tx: mpsc::UnboundedSender<Candle>) -> Result<()> {
        let mut delay = RECONNECT_INITIAL_DELAY_MS;

        loop {
            info!("Connecting to Binance WebSocket...");
            
            match self.connect_and_stream(tx.clone()).await {
                Ok(_) => {
                    info!("WebSocket connection closed normally");
                    break;
                }
                Err(e) => {
                    error!("WebSocket error: {}", e);
                    warn!("Reconnecting in {}ms...", delay);
                    
                    tokio::time::sleep(tokio::time::Duration::from_millis(delay)).await;
                    
                    // Exponential backoff
                    delay = (delay * RECONNECT_MULTIPLIER).min(RECONNECT_MAX_DELAY_MS);
                }
            }
        }

        Ok(())
    }

    async fn connect_and_stream(
        &self,
        tx: mpsc::UnboundedSender<Candle>,
    ) -> Result<()> {
        // For simplicity, connect to first symbol only for now
        // In production, you'd spawn multiple connections or use proper combined streams
        let symbol = self.symbols.first()
            .ok_or_else(|| anyhow::anyhow!("No symbols configured"))?;
        
        let url = format!(
            "wss://stream.binance.com:9443/ws/{}@kline_{}",
            symbol.to_lowercase(),
            INTERVAL
        );

        info!("Connecting to: {}", url);
        
        let (ws_stream, response) = connect_async(&url)
            .await
            .map_err(|e| {
                error!("WebSocket connection failed: {:?}", e);
                anyhow::anyhow!("Failed to connect to WebSocket: {}", e)
            })?;

        info!("WebSocket connected successfully for {} (status: {:?})", symbol, response.status());
        
        let (mut _write, mut read) = ws_stream.split();

        // Read messages from WebSocket
        while let Some(msg) = read.next().await {
            match msg {
                Ok(Message::Text(text)) => {
                    match parse_kline_message(&text) {
                        Ok(candle) => {
                            if let Err(e) = tx.send(candle) {
                                error!("Failed to send candle: {}", e);
                                break;
                            }
                        }
                        Err(e) => {
                            warn!("Failed to parse message: {}", e);
                        }
                    }
                }
                Ok(Message::Ping(_data)) => {
                    // Respond to ping with pong
                    info!("Received ping, sending pong");
                }
                Ok(Message::Close(_)) => {
                    info!("WebSocket closed by server");
                    break;
                }
                Err(e) => {
                    error!("WebSocket error: {}", e);
                    return Err(anyhow::anyhow!("WebSocket error: {}", e));
                }
                _ => {}
            }
        }

        Ok(())
    }
}

/// Parse kline event message
fn parse_kline_message(text: &str) -> Result<Candle> {
    let event: KlineEventWrapper = serde_json::from_str(text)
        .context("Failed to parse kline event")?;
    
    // Only process closed candles
    if !event.kline.is_closed {
        return Err(anyhow::anyhow!("Candle not yet closed"));
    }
    
    parse_kline_data(&event.kline)
}

/// Parse kline data into Candle
fn parse_kline_data(kline: &KlineData) -> Result<Candle> {
    let symbol = kline.symbol.clone();
    
    let open_time = DateTime::from_timestamp_millis(kline.start_time)
        .context("Invalid open time")?;
    
    let close_time = DateTime::from_timestamp_millis(kline.end_time)
        .context("Invalid close time")?;

    let open = kline.open.parse::<f64>()
        .context("Failed to parse open price")?;
    
    let high = kline.high.parse::<f64>()
        .context("Failed to parse high price")?;
    
    let low = kline.low.parse::<f64>()
        .context("Failed to parse low price")?;
    
    let close = kline.close.parse::<f64>()
        .context("Failed to parse close price")?;
    
    let volume = kline.volume.parse::<f64>()
        .context("Failed to parse volume")?;

    Ok(Candle::new(
        symbol,
        open_time,
        close_time,
        open,
        high,
        low,
        close,
        volume,
    ))
}
