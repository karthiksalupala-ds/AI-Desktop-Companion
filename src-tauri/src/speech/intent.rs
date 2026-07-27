/// The speech intent describes WHAT the companion wants to say — not HOW.
/// The SpeechEngine converts intent → a phrase from the appropriate bank.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SpeechIntent {
    Greet,        // Acknowledge user's presence
    Celebrate,    // Success / achievement
    Encourage,    // Progress is happening
    Warn,         // Something went wrong
    Observe,      // Watching / tracking something
    Wonder,       // Curious / investigating
    CheckIn,      // Reach out after silence
    Comfort,      // User is struggling
    Acknowledge,  // General acknowledgment
}
