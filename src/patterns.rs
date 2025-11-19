use crate::candle::Candle;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum PatternType {
    BullishEngulfing,
    BearishEngulfing,
    Hammer,
    Doji,
}

impl PatternType {
    pub fn strength(&self) -> f64 {
        match self {
            PatternType::BullishEngulfing | PatternType::BearishEngulfing => 1.0,
            PatternType::Hammer => 0.8,
            PatternType::Doji => 0.4,
        }
    }

    #[allow(dead_code)]
    pub fn is_bullish(&self) -> bool {
        matches!(self, PatternType::BullishEngulfing | PatternType::Hammer)
    }

    #[allow(dead_code)]
    pub fn is_bearish(&self) -> bool {
        matches!(self, PatternType::BearishEngulfing)
    }
}

impl std::fmt::Display for PatternType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            PatternType::BullishEngulfing => write!(f, "BullishEngulfing"),
            PatternType::BearishEngulfing => write!(f, "BearishEngulfing"),
            PatternType::Hammer => write!(f, "Hammer"),
            PatternType::Doji => write!(f, "Doji"),
        }
    }
}

/// Detect Bullish Engulfing pattern
/// Previous candle is bearish, current candle is bullish and engulfs the previous body
pub fn detect_bullish_engulfing(candles: &[Candle]) -> bool {
    if candles.len() < 2 {
        return false;
    }

    let prev = &candles[candles.len() - 2];
    let curr = &candles[candles.len() - 1];

    // Previous must be bearish, current must be bullish
    if !prev.is_bearish() || !curr.is_bullish() {
        return false;
    }

    // Current candle's body must engulf previous candle's body
    curr.open <= prev.close && curr.close >= prev.open
}

/// Detect Bearish Engulfing pattern
/// Previous candle is bullish, current candle is bearish and engulfs the previous body
pub fn detect_bearish_engulfing(candles: &[Candle]) -> bool {
    if candles.len() < 2 {
        return false;
    }

    let prev = &candles[candles.len() - 2];
    let curr = &candles[candles.len() - 1];

    // Previous must be bullish, current must be bearish
    if !prev.is_bullish() || !curr.is_bearish() {
        return false;
    }

    // Current candle's body must engulf previous candle's body
    curr.open >= prev.close && curr.close <= prev.open
}

/// Detect Hammer pattern
/// Small body at the top, long lower wick (at least 2x body), minimal upper wick
pub fn detect_hammer(candles: &[Candle]) -> bool {
    if candles.is_empty() {
        return false;
    }

    let candle = &candles[candles.len() - 1];
    let body = candle.body_size();
    let lower_wick = candle.lower_wick();
    let upper_wick = candle.upper_wick();
    let range = candle.range();

    if range == 0.0 {
        return false;
    }

    // Lower wick should be at least 2x the body size
    // Upper wick should be small (less than body)
    // Body should be in the upper part of the range
    lower_wick >= body * 2.0 && upper_wick < body && body < range * 0.3
}

/// Detect Doji pattern
/// Open and close are very close (body is less than 0.1% of the range)
pub fn detect_doji(candles: &[Candle]) -> bool {
    if candles.is_empty() {
        return false;
    }

    let candle = &candles[candles.len() - 1];
    let body = candle.body_size();
    let range = candle.range();

    if range == 0.0 {
        return false;
    }

    // Body should be very small compared to range
    body / range < 0.001
}

/// Detect all patterns in the given candles
pub fn detect_patterns(candles: &[Candle]) -> Vec<PatternType> {
    let mut patterns = Vec::new();

    if detect_bullish_engulfing(candles) {
        patterns.push(PatternType::BullishEngulfing);
    }
    if detect_bearish_engulfing(candles) {
        patterns.push(PatternType::BearishEngulfing);
    }
    if detect_hammer(candles) {
        patterns.push(PatternType::Hammer);
    }
    if detect_doji(candles) {
        patterns.push(PatternType::Doji);
    }

    patterns
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::Utc;

    fn create_candle(open: f64, high: f64, low: f64, close: f64) -> Candle {
        Candle::new(
            "TEST".to_string(),
            Utc::now(),
            Utc::now(),
            open,
            high,
            low,
            close,
            1000.0,
        )
    }

    #[test]
    fn test_bullish_engulfing() {
        let candles = vec![
            create_candle(100.0, 100.0, 95.0, 96.0), // Bearish
            create_candle(95.0, 102.0, 94.0, 101.0), // Bullish engulfing
        ];
        assert!(detect_bullish_engulfing(&candles));
    }

    #[test]
    fn test_bearish_engulfing() {
        let candles = vec![
            create_candle(95.0, 101.0, 95.0, 100.0), // Bullish
            create_candle(101.0, 102.0, 94.0, 96.0), // Bearish engulfing
        ];
        assert!(detect_bearish_engulfing(&candles));
    }

    #[test]
    fn test_hammer() {
        let candle = create_candle(100.0, 101.0, 90.0, 99.0); // Long lower wick
        assert!(detect_hammer(&vec![candle]));
    }

    #[test]
    fn test_doji() {
        let candle = create_candle(100.0, 102.0, 98.0, 100.01); // Very small body
        assert!(detect_doji(&vec![candle]));
    }
}
