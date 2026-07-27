use serde::{Deserialize, Serialize};

/// Fixed personality traits loaded on startup. Never change at runtime.
/// Behavior EMERGES from these traits — they are not behavior categories.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PersonalityProfile {
    /// Tendency to be playful, joke, act silly               (0.0–1.0)
    pub playfulness:    f32,
    /// Drive to explore, investigate, understand              (0.0–1.0)
    pub curiosity:      f32,
    /// Self-assurance, directness in decisions               (0.0–1.0)
    pub confidence:     f32,
    /// Care for user's emotional state                        (0.0–1.0)
    pub empathy:        f32,
    /// Frequency and willingness to speak                     (0.0–1.0)
    pub talkativeness:  f32,
    /// Willingness to wait without acting                     (0.0–1.0)
    pub patience:       f32,
    /// Physical activity level, preference for movement       (0.0–1.0)
    pub energy:         f32,
    /// Tendency toward wit and levity                         (0.0–1.0)
    pub humor:          f32,
}

impl Default for PersonalityProfile {
    fn default() -> Self {
        Self {
            playfulness:   0.65,
            curiosity:     0.80,
            confidence:    0.55,
            empathy:       0.70,
            talkativeness: 0.60,
            patience:      0.75,
            energy:        0.60,
            humor:         0.50,
        }
    }
}
