/// Application configuration constants

/// Symbols to monitor
pub const SYMBOLS: &[&str] = &["BTCUSDT", "ETHUSDT", "SOLUSDT"];

/// Kline interval (4 hours)
pub const INTERVAL: &str = "4h";

/// Maximum number of candles to keep in buffer
pub const MAX_CANDLE_BUFFER_SIZE: usize = 100;

/// Minimum number of candles required for pattern detection
pub const MIN_CANDLES_FOR_DETECTION: usize = 50;

/// Volume confirmation threshold (ratio)
#[allow(dead_code)]
pub const VOLUME_CONFIRMATION_THRESHOLD: f64 = 1.5;

/// Signal score threshold
pub const SIGNAL_SCORE_THRESHOLD: f64 = 0.75;

/// WebSocket reconnection settings
pub const RECONNECT_INITIAL_DELAY_MS: u64 = 1000;
pub const RECONNECT_MAX_DELAY_MS: u64 = 30000;
pub const RECONNECT_MULTIPLIER: u64 = 2;

/// Scoring weights
pub const PATTERN_WEIGHT: f64 = 0.5;
pub const VOLUME_WEIGHT: f64 = 0.3;
pub const TREND_WEIGHT: f64 = 0.2;
