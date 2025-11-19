use crate::candle::Candle;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum TrendDirection {
    Bullish,
    Bearish,
    Neutral,
}

/// Calculate Simple Moving Average
pub fn sma(values: &[f64], period: usize) -> Option<f64> {
    if values.len() < period {
        return None;
    }
    let sum: f64 = values.iter().rev().take(period).sum();
    Some(sum / period as f64)
}

/// Calculate Exponential Moving Average
pub fn ema(values: &[f64], period: usize) -> Option<f64> {
    if values.len() < period {
        return None;
    }

    let multiplier = 2.0 / (period as f64 + 1.0);
    
    // Start with SMA for the first EMA value
    let initial_sma: f64 = values.iter().take(period).sum::<f64>() / period as f64;
    
    let mut ema_value = initial_sma;
    
    // Calculate EMA for remaining values
    for &price in values.iter().skip(period) {
        ema_value = (price - ema_value) * multiplier + ema_value;
    }
    
    Some(ema_value)
}

/// Calculate EMA from candles (using close prices)
pub fn calculate_ema(candles: &[Candle], period: usize) -> Option<f64> {
    let closes: Vec<f64> = candles.iter().map(|c| c.close).collect();
    ema(&closes, period)
}

/// Calculate volume moving average
pub fn volume_ma(candles: &[Candle], period: usize) -> Option<f64> {
    if candles.len() < period {
        return None;
    }
    let volumes: Vec<f64> = candles.iter().map(|c| c.volume).collect();
    sma(&volumes, period)
}

/// Calculate volume ratio (current volume / MA20)
pub fn volume_ratio(candles: &[Candle]) -> Option<f64> {
    if candles.is_empty() {
        return None;
    }
    
    let current_volume = candles.last()?.volume;
    let ma20 = volume_ma(candles, 20)?;
    
    if ma20 == 0.0 {
        return None;
    }
    
    Some(current_volume / ma20)
}

/// Determine trend direction based on EMA20 vs EMA50
pub fn trend_direction(candles: &[Candle]) -> Option<TrendDirection> {
    let ema20 = calculate_ema(candles, 20)?;
    let ema50 = calculate_ema(candles, 50)?;
    
    let diff = ema20 - ema50;
    let threshold = ema50 * 0.001; // 0.1% threshold to avoid noise
    
    if diff > threshold {
        Some(TrendDirection::Bullish)
    } else if diff < -threshold {
        Some(TrendDirection::Bearish)
    } else {
        Some(TrendDirection::Neutral)
    }
}

/// Check if volume is confirmed (ratio >= 1.5)
#[allow(dead_code)]
pub fn is_volume_confirmed(candles: &[Candle]) -> bool {
    if let Some(ratio) = volume_ratio(candles) {
        ratio >= 1.5
    } else {
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sma() {
        let values = vec![1.0, 2.0, 3.0, 4.0, 5.0];
        assert_eq!(sma(&values, 3), Some(4.0)); // (3+4+5)/3
        assert_eq!(sma(&values, 5), Some(3.0)); // (1+2+3+4+5)/5
        assert_eq!(sma(&values, 6), None); // Not enough data
    }

    #[test]
    fn test_ema() {
        let values = vec![1.0, 2.0, 3.0, 4.0, 5.0];
        let result = ema(&values, 3);
        assert!(result.is_some());
        assert!(result.unwrap() > 3.0); // EMA should be weighted toward recent values
    }
}
