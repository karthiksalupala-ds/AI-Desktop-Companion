use super::intent::SpeechIntent;
use super::banks;
use rand::seq::SliceRandom;
use std::collections::{HashMap, VecDeque};

const MAX_DEDUP: usize = 3;

/// Generates non-repeating phrases for speech intents.
/// Applies talkativeness gate to filter unnecessary speech.
pub struct PhraseGenerator {
    used: HashMap<SpeechIntent, VecDeque<String>>,
}

impl PhraseGenerator {
    pub fn new() -> Self {
        Self {
            used: HashMap::new(),
        }
    }

    /// Generate a phrase for the given intent.
    /// Returns None if talkativeness gate blocks it.
    pub fn generate(&mut self, intent: SpeechIntent, talkativeness: f32) -> Option<String> {
        // Urgent intents bypass the talkativeness gate
        let is_urgent = matches!(
            intent,
            SpeechIntent::Warn | SpeechIntent::CheckIn | SpeechIntent::Greet
        );

        if !is_urgent {
            // The lower talkativeness is, the more likely we skip speaking
            let skip_prob = (1.0 - talkativeness) * 0.55;
            if rand::random::<f32>() < skip_prob {
                return None;
            }
        }

        let bank: &[&str] = match intent {
            SpeechIntent::Greet       => banks::GREET,
            SpeechIntent::Celebrate   => banks::CELEBRATE,
            SpeechIntent::Encourage   => banks::ENCOURAGE,
            SpeechIntent::Warn        => banks::WARN,
            SpeechIntent::Observe     => banks::OBSERVE,
            SpeechIntent::Wonder      => banks::WONDER,
            SpeechIntent::CheckIn     => banks::CHECKIN,
            SpeechIntent::Comfort     => banks::COMFORT,
            SpeechIntent::Acknowledge => banks::ACKNOWLEDGE,
        };

        let mut rng = rand::thread_rng();
        let used = self.used.entry(intent).or_default();

        // Filter out recently used phrases
        let fresh: Vec<&&str> = bank.iter()
            .filter(|&&p| !used.contains(&p.to_string()))
            .collect();

        let pool: Vec<&&str> = if fresh.is_empty() {
            // All phrases used — reset and pick from full bank
            used.clear();
            bank.iter().collect()
        } else {
            fresh
        };

        let chosen = **pool.choose(&mut rng)?;

        // Track usage with rolling dedup window
        if used.len() >= MAX_DEDUP {
            used.pop_front();
        }
        used.push_back(chosen.to_string());

        Some(chosen.to_string())
    }
}
