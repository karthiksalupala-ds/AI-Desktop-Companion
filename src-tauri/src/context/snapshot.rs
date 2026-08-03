use super::signal::ContextSignal;
use std::time::{Duration, Instant};

const SIGNAL_TTL: Duration = Duration::from_secs(5 * 60);

struct TimestampedSignal {
    signal:     ContextSignal,
    confidence: f32,
    timestamp:  Instant,
}

impl TimestampedSignal {
    fn is_expired(&self) -> bool {
        self.timestamp.elapsed() > SIGNAL_TTL
    }
}

/// Rolling window of active context signals with confidence scores.
/// Old signals expire automatically after 5 minutes.
pub struct ContextSnapshot {
    signals: Vec<TimestampedSignal>,
}

impl ContextSnapshot {
    pub fn new() -> Self {
        Self { signals: Vec::new() }
    }

    pub fn add_signal(&mut self, signal: ContextSignal, confidence: f32) {
        // Do not persist transient event signals
        if matches!(
            signal,
            ContextSignal::AiChat { .. }
                | ContextSignal::UserChat { .. }
                | ContextSignal::MemoryUpdate { .. }
                | ContextSignal::StateTransition { .. }
        ) {
            return;
        }

        self.signals.retain(|s| !s.is_expired());

        // Replace existing signal of same variant
        self.signals.retain(|s| {
            std::mem::discriminant(&s.signal) != std::mem::discriminant(&signal)
        });

        self.signals.push(TimestampedSignal {
            signal,
            confidence,
            timestamp: Instant::now(),
        });
    }

    pub fn active_signals(&self) -> Vec<ContextSignal> {
        self.signals.iter()
            .filter(|s| !s.is_expired())
            .map(|s| s.signal.clone())
            .collect()
    }

    pub fn has_signal<F: Fn(&ContextSignal) -> bool>(&self, pred: F) -> bool {
        self.signals.iter().any(|s| !s.is_expired() && pred(&s.signal))
    }
}
