use serde::Serialize;

/// Companion's current emotional mood.
/// Mood is ALWAYS calculated from context — never random.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum Mood {
    Neutral,    // Baseline resting state
    Happy,      // Build success, user celebrating
    Concerned,  // Repeated failures, user frustrated
    Focused,    // Heavy coding, long uninterrupted work
    Lonely,     // User away for extended period
    Curious,    // New process, unfamiliar output
    Tired,      // Late night, very long session
    Excited,    // First success after series of failures
}

impl Mood {
    pub fn label(self) -> &'static str {
        match self {
            Mood::Neutral   => "Neutral",
            Mood::Happy     => "Happy",
            Mood::Concerned => "Concerned",
            Mood::Focused   => "Focused",
            Mood::Lonely    => "Lonely",
            Mood::Curious   => "Curious",
            Mood::Tired     => "Tired",
            Mood::Excited   => "Excited",
        }
    }
}

/// Full emotional state: mood + intensity + valence
#[derive(Debug, Clone, Serialize)]
pub struct EmotionalState {
    pub mood:      Mood,
    /// How strongly the mood is felt  (0.0–1.0)
    pub intensity: f32,
    /// Positive/negative axis         (-1.0 negative → +1.0 positive)
    pub valence:   f32,
}

impl Default for EmotionalState {
    fn default() -> Self {
        Self {
            mood:      Mood::Neutral,
            intensity: 0.5,
            valence:   0.0,
        }
    }
}
