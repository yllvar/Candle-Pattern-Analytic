use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Candle {
    pub symbol: String,
    pub open_time: DateTime<Utc>,
    pub close_time: DateTime<Utc>,
    pub open: f64,
    pub high: f64,
    pub low: f64,
    pub close: f64,
    pub volume: f64,
}

impl Candle {
    pub fn new(
        symbol: String,
        open_time: DateTime<Utc>,
        close_time: DateTime<Utc>,
        open: f64,
        high: f64,
        low: f64,
        close: f64,
        volume: f64,
    ) -> Self {
        Self {
            symbol,
            open_time,
            close_time,
            open,
            high,
            low,
            close,
            volume,
        }
    }

    pub fn is_bullish(&self) -> bool {
        self.close > self.open
    }

    pub fn is_bearish(&self) -> bool {
        self.close < self.open
    }

    pub fn body_size(&self) -> f64 {
        (self.close - self.open).abs()
    }

    pub fn upper_wick(&self) -> f64 {
        self.high - self.open.max(self.close)
    }

    pub fn lower_wick(&self) -> f64 {
        self.open.min(self.close) - self.low
    }

    pub fn range(&self) -> f64 {
        self.high - self.low
    }
}

pub struct CandleBuffer {
    #[allow(dead_code)]
    pub symbol: String,
    candles: Vec<Candle>,
    max_size: usize,
}

impl CandleBuffer {
    pub fn new(symbol: String, max_size: usize) -> Self {
        Self {
            symbol,
            candles: Vec::with_capacity(max_size),
            max_size,
        }
    }

    pub fn add(&mut self, candle: Candle) {
        self.candles.push(candle);
        if self.candles.len() > self.max_size {
            self.candles.remove(0);
        }
    }

    #[allow(dead_code)]
    pub fn get_last(&self, n: usize) -> Option<&[Candle]> {
        if self.candles.len() < n {
            return None;
        }
        let start = self.candles.len() - n;
        Some(&self.candles[start..])
    }

    pub fn get_all(&self) -> &[Candle] {
        &self.candles
    }

    pub fn len(&self) -> usize {
        self.candles.len()
    }

    #[allow(dead_code)]
    pub fn is_empty(&self) -> bool {
        self.candles.is_empty()
    }
}
