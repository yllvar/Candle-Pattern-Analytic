# Candlestick Pattern Analytic CLI Application 

A Rust CLI application for real-time candlestick pattern detection on cryptocurrency markets using Binance WebSocket streams.

## Features

- **Real-time WebSocket Streaming**: Connects to Binance for live 4-hour kline data
- **Multi-Symbol Support**: Monitors BTCUSDT, ETHUSDT, and SOLUSDT simultaneously
- **Pattern Detection**: Identifies key candlestick patterns:
  - Bullish Engulfing
  - Bearish Engulfing
  - Hammer
  - Doji
- **Volume Confirmation**: Validates patterns using volume ratio (current / MA20)
- **Trend Filtering**: Uses EMA20/EMA50 crossover for trend alignment
- **Scoring Model**: Weighted scoring system combining pattern strength, volume, and trend
- **Structured Logging**: Dual output with human-readable console logs and JSON file logs
- **Auto-Reconnection**: Exponential backoff for WebSocket reconnection

## Architecture

```
┌─────────────────┐
│  Binance WS     │
│  (4h klines)    │
└────────┬────────┘
         │
         ▼
┌─────────────────┐
│  Connector      │
│  (connector.rs) │
└────────┬────────┘
         │ mpsc channel
         ▼
┌─────────────────┐
│  Signal Engine  │
│  (engine.rs)    │
├─────────────────┤
│ • Candle Buffer │
│ • Indicators    │
│ • Patterns      │
│ • Scoring       │
└────────┬────────┘
         │
         ▼
┌─────────────────┐
│  CLI Output     │
│  + JSON Logs    │
└─────────────────┘
```

## Installation

### Prerequisites

- Rust 1.70+ (2021 edition)
- Internet connection for Binance WebSocket

### Build

```bash
cd rust-quant-cli
cargo build --release
```

## Usage

### Run with default settings

```bash
cargo run --release
```

### Run with verbose logging

```bash
cargo run --release -- --verbose
```

### Run compiled binary

```bash
./target/release/rust-quant-cli
```

## Pattern Detection

### Bullish Engulfing
- Previous candle is bearish (red)
- Current candle is bullish (green)
- Current candle's body completely engulfs the previous candle's body
- **Strength**: 1.0

### Bearish Engulfing
- Previous candle is bullish (green)
- Current candle is bearish (red)
- Current candle's body completely engulfs the previous candle's body
- **Strength**: 1.0

### Hammer
- Small body at the top of the range
- Long lower wick (at least 2x the body size)
- Minimal upper wick (less than body size)
- **Strength**: 0.8

### Doji
- Open and close prices are nearly identical
- Body is less than 0.1% of the total range
- **Strength**: 0.4

## Scoring Model

Signals are generated when the total score exceeds **0.75**.

```
score = 0.5 × pattern_strength + 0.3 × volume_score + 0.2 × trend_score
```

Where:
- **pattern_strength**: Based on pattern type (see above)
- **volume_score**: `min(1.0, volume_ratio / 2.0)`
- **trend_score**: 1.0 if trend-aligned, 0.0 otherwise

### Volume Confirmation

```
volume_ratio = current_volume / MA20(volume)
```

Confirmed when `volume_ratio >= 1.5`

### Trend Filter

- **Bullish trend**: EMA20 >= EMA50 → Allows bullish patterns
- **Bearish trend**: EMA20 <= EMA50 → Allows bearish patterns

## Output Format

### Console Signal

```
🚨 ═══════════════════════════════════════════════════════
[2025-11-19T16:00Z] SIGNAL BTCUSDT 4h — BullishEngulfing
Score: 0.81 | Volume: 2.9x | Trend: bullish
═══════════════════════════════════════════════════════
```

### JSON Log (./logs/app.log)

```json
{
  "timestamp": "2025-11-19T16:00:00Z",
  "level": "INFO",
  "fields": {
    "symbol": "BTCUSDT",
    "pattern": "BullishEngulfing",
    "score": 0.81,
    "volume_ratio": 2.9,
    "trend": "bullish"
  },
  "target": "rust_quant_cli::engine"
}
```

## Configuration

Edit `src/config.rs` to customize:

- **SYMBOLS**: Add or remove trading pairs
- **INTERVAL**: Change timeframe (e.g., "1h", "4h", "1d")
- **SIGNAL_SCORE_THRESHOLD**: Adjust signal sensitivity
- **VOLUME_CONFIRMATION_THRESHOLD**: Modify volume filter
- **MAX_CANDLE_BUFFER_SIZE**: Change buffer size

## Project Structure

```
rust-quant-cli/
├── Cargo.toml              # Dependencies and metadata
├── README.md               # This file
├── src/
│   ├── main.rs            # Application entry point
│   ├── candle.rs          # Candle data structures
│   ├── config.rs          # Configuration constants
│   ├── connector.rs       # Binance WebSocket client
│   ├── engine.rs          # Signal detection engine
│   ├── indicators.rs      # Technical indicators (SMA, EMA)
│   ├── logging.rs         # Logging setup
│   └── patterns.rs        # Pattern detection algorithms
└── logs/
    └── app.log            # JSON logs (created at runtime)
```

## Technical Indicators

### Simple Moving Average (SMA)

```rust
SMA(n) = (P₁ + P₂ + ... + Pₙ) / n
```

### Exponential Moving Average (EMA)

```rust
EMA(t) = Price(t) × k + EMA(t-1) × (1 - k)
where k = 2 / (n + 1)
```

## Error Handling

- **WebSocket disconnection**: Auto-reconnect with exponential backoff (1s → 2s → 4s → max 30s)
- **Malformed messages**: Logged and skipped, does not crash the application
- **Insufficient data**: Patterns require minimum 50 candles before detection begins

## Troubleshooting

### No signals appearing

- **Wait for buffer**: The system needs 50 candles (200 hours = ~8 days for 4h interval)
- **Market conditions**: Patterns may not be present in current market
- **Lower threshold**: Adjust `SIGNAL_SCORE_THRESHOLD` in config.rs

### WebSocket connection issues

- Check internet connection
- Verify Binance API is accessible
- Review logs in `./logs/app.log` for detailed error messages

### High CPU usage

- Reduce `MAX_CANDLE_BUFFER_SIZE` in config.rs
- Monitor fewer symbols by editing `SYMBOLS` array

## Dependencies

- **tokio**: Async runtime
- **binance**: WebSocket client for Binance
- **tracing**: Structured logging
- **serde**: Serialization/deserialization
- **clap**: CLI argument parsing
- **chrono**: Date/time handling
- **anyhow**: Error handling

## License

MIT

## Disclaimer

This software is for educational purposes only. Do not use for actual trading without thorough testing and risk management. Cryptocurrency trading carries significant risk.
