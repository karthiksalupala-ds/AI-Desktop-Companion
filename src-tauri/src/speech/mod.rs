pub mod banks;
pub mod generator;
pub mod intent;

pub use intent::SpeechIntent;

use crate::voice::Voice;
use generator::PhraseGenerator;

/// Converts speech intents into spoken phrases.
/// Never hardcodes sentences in logic — only in the phrase banks.
pub struct SpeechEngine {
    generator: PhraseGenerator,
    voice:     Voice,
}

impl SpeechEngine {
    pub fn new(voice: Voice) -> Self {
        Self {
            generator: PhraseGenerator::new(),
            voice,
        }
    }

    /// Attempt to generate and speak a phrase for the given intent.
    /// The talkativeness trait gates non-urgent speech.
    /// Returns the spoken phrase if speech occurred.
    pub fn speak_intent(&mut self, intent: SpeechIntent, talkativeness: f32) -> Option<String> {
        let text = self.generator.generate(intent, talkativeness)?;
        self.voice.speak(text.clone());
        Some(text)
    }

    /// Force speech regardless of talkativeness (for urgent situations)
    pub fn speak_forced(&mut self, intent: SpeechIntent) -> Option<String> {
        let text = self.generator.generate(intent, 1.0)?;
        self.voice.speak(text.clone());
        Some(text)
    }
    
    /// Speaks raw text directly, bypassing the phrase generator.
    /// Used by the AI LLM output.
    pub fn speak_text(&self, text: &str) {
        self.voice.speak(text.to_string());
    }
    
    pub fn voice(&self) -> &Voice {
        &self.voice
    }
}
