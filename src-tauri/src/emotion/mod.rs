pub mod state;

pub use state::{EmotionalState, Mood};

use crate::context::signal::ContextSignal;
use std::time::Instant;

/// Calculates and maintains the companion's emotional state.
/// Emotion is NEVER random — always derived from context signals.
/// Mood naturally drifts back toward Neutral over time.
pub struct EmotionEngine {
    state:       EmotionalState,
    last_update: Instant,
}

impl EmotionEngine {
    pub fn new() -> Self {
        Self {
            state:       EmotionalState::default(),
            last_update: Instant::now(),
        }
    }

    pub fn state(&self) -> &EmotionalState {
        &self.state
    }

    /// Drift mood gradually toward Neutral. Called every brain tick.
    pub fn drift(&mut self) {
        let delta = self.last_update.elapsed().as_secs_f32();
        self.last_update = Instant::now();

        // Intensity decays with ~5-minute half-life
        let decay = 0.002 * delta;
        self.state.intensity = (self.state.intensity - decay).clamp(0.1, 1.0);

        // Valence drifts toward 0
        self.state.valence *= 1.0 - (0.001 * delta).min(0.5);

        // If intensity falls very low, mood resets to Neutral
        if self.state.intensity < 0.15 {
            self.state.mood = Mood::Neutral;
        }
    }

    pub fn process_signal(&mut self, signal: &ContextSignal) {
        let (new_mood, boost, valence) = derive_mood(signal);

        // Only shift if the new signal has significant strength OR current emotion has decayed
        if boost > self.state.intensity * 0.5 || self.state.intensity < 0.3 {
            self.state.mood = new_mood;
            self.state.intensity = (self.state.intensity + boost).min(1.0);
            self.state.valence = valence;
        } else {
            // Otherwise just gently nudge intensity
            self.state.intensity = (self.state.intensity + (boost * 0.2)).min(1.0);
        }
        self.last_update = Instant::now();
    }

    pub fn snapshot(&self) -> EmotionalState {
        self.state.clone()
    }
}

/// Derive target mood, intensity boost, and valence from a context signal
fn derive_mood(signal: &ContextSignal) -> (Mood, f32, f32) {
    match signal {
        ContextSignal::BuildSucceeded { .. } =>
            (Mood::Excited,   0.70, 0.85),

        ContextSignal::BuildFailed { count, .. } => {
            if *count >= 3 {
                (Mood::Concerned, 0.70, -0.65)
            } else {
                (Mood::Curious,   0.40, -0.25)
            }
        }

        ContextSignal::UserFrustrated { confidence } =>
            (Mood::Concerned, 0.60 * confidence, -0.70),

        ContextSignal::UserIsFocused { .. } =>
            (Mood::Focused,   0.50, 0.30),

        ContextSignal::UserIsAway { duration_secs } => {
            if *duration_secs > 1800 {
                (Mood::Lonely,  0.60, -0.30)
            } else {
                (Mood::Curious, 0.30, 0.00)
            }
        }

        ContextSignal::LateNight | ContextSignal::EarlyMorning =>
            (Mood::Tired,     0.50, -0.20),

        ContextSignal::SystemUnderLoad { .. } =>
            (Mood::Curious,   0.35, 0.10),

        ContextSignal::BuildInProgress { .. } =>
            (Mood::Curious,   0.30, 0.20),

        ContextSignal::LongSession { .. } =>
            (Mood::Tired,     0.45, -0.15),

        ContextSignal::UserActive | ContextSignal::NewActivity =>
            (Mood::Happy,     0.30, 0.50),

        _ => (Mood::Neutral, 0.10, 0.00),
    }
}
