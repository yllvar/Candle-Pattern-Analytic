use crate::candle::{Candle, CandleBuffer};
use crate::config::*;
use crate::indicators::{trend_direction, volume_ratio, TrendDirection};
use crate::patterns::{detect_patterns, PatternType};
use std::collections::HashMap;
use tracing::{info, warn};

pub struct SignalEngine {
    buffers: HashMap<String, CandleBuffer>,
}

impl SignalEngine {
    pub fn new(symbols: Vec<String>) -> Self {
        let mut buffers = HashMap::new();
        for symbol in symbols {
            buffers.insert(
                symbol.clone(),
                CandleBuffer::new(symbol, MAX_CANDLE_BUFFER_SIZE),
            );
        }
        Self { buffers }
    }

    /// Process incoming candle and check for signals
    pub fn process_candle(&mut self, candle: Candle) {
        let symbol = candle.symbol.clone();
        
        // Add candle to buffer
        if let Some(buffer) = self.buffers.get_mut(&symbol) {
            buffer.add(candle);
            
            // Only process if we have enough candles
            if buffer.len() >= MIN_CANDLES_FOR_DETECTION {
                self.check_for_signals(&symbol);
            } else {
                info!(
                    "Buffering candles for {}: {}/{}",
                    symbol,
                    buffer.len(),
                    MIN_CANDLES_FOR_DETECTION
                );
            }
        }
    }

    /// Check for trading signals
    fn check_for_signals(&self, symbol: &str) {
        let buffer = match self.buffers.get(symbol) {
            Some(b) => b,
            None => return,
        };

        let candles = buffer.get_all();
        
        // Detect patterns
        let patterns = detect_patterns(candles);
        
        if patterns.is_empty() {
            return;
        }

        // Get trend direction
        let trend = match trend_direction(candles) {
            Some(t) => t,
            None => {
                warn!("Unable to calculate trend for {}", symbol);
                return;
            }
        };

        // Get volume ratio
        let vol_ratio = match volume_ratio(candles) {
            Some(r) => r,
            None => {
                warn!("Unable to calculate volume ratio for {}", symbol);
                return;
            }
        };

        // Check each pattern
        for pattern in patterns {
            if let Some(signal) = self.evaluate_signal(symbol, pattern, trend, vol_ratio) {
                self.print_signal(signal);
            }
        }
    }

    /// Evaluate if a pattern generates a valid signal
    fn evaluate_signal(
        &self,
        symbol: &str,
        pattern: PatternType,
        trend: TrendDirection,
        vol_ratio: f64,
    ) -> Option<Signal> {
        // Check trend alignment
        let trend_aligned = match pattern {
            PatternType::BullishEngulfing | PatternType::Hammer => {
                matches!(trend, TrendDirection::Bullish)
            }
            PatternType::BearishEngulfing => {
                matches!(trend, TrendDirection::Bearish)
            }
            PatternType::Doji => true, // Doji can appear in any trend
        };

        // Calculate scores
        let pattern_strength = pattern.strength();
        let volume_score = (vol_ratio / 2.0).min(1.0);
        let trend_score = if trend_aligned { 1.0 } else { 0.0 };

        // Calculate total score
        let score = PATTERN_WEIGHT * pattern_strength
            + VOLUME_WEIGHT * volume_score
            + TREND_WEIGHT * trend_score;

        // Check if signal threshold is met
        if score >= SIGNAL_SCORE_THRESHOLD {
            Some(Signal {
                symbol: symbol.to_string(),
                pattern,
                score,
                volume_ratio: vol_ratio,
                trend,
                trend_aligned,
            })
        } else {
            None
        }
    }

    /// Print signal to console
    fn print_signal(&self, signal: Signal) {
        let timestamp = chrono::Utc::now().format("%Y-%m-%dT%H:%MZ");
        let trend_str = match signal.trend {
            TrendDirection::Bullish => "bullish",
            TrendDirection::Bearish => "bearish",
            TrendDirection::Neutral => "neutral",
        };

        println!("\n🚨 ═══════════════════════════════════════════════════════");
        println!("[{}] SIGNAL {} {} — {}", 
            timestamp, 
            signal.symbol, 
            INTERVAL,
            signal.pattern
        );
        println!("Score: {:.2} | Volume: {:.1}x | Trend: {}", 
            signal.score, 
            signal.volume_ratio,
            trend_str
        );
        println!("═══════════════════════════════════════════════════════\n");

        info!(
            symbol = %signal.symbol,
            pattern = %signal.pattern,
            score = %signal.score,
            volume_ratio = %signal.volume_ratio,
            trend = %trend_str,
            "Signal detected"
        );
    }
}

#[derive(Debug)]
#[allow(dead_code)]
struct Signal {
    symbol: String,
    pattern: PatternType,
    score: f64,
    volume_ratio: f64,
    trend: TrendDirection,
    trend_aligned: bool,
}
