pub mod registry;

use serde::Serialize;

/// What the companion does conceptually.
/// Behavior is NOT animation — behavior drives animation selection.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize)]
pub enum BehaviorKind {
    Observe,             // Watch what's happening
    Think,               // Processing / reasoning
    Wait,                // Attentive standby
    Celebrate,           // Success!
    Comfort,             // User is struggling
    Encourage,           // Progress happening
    Warn,                // Something wrong
    Greet,               // Acknowledge user arrival
    Investigate,         // Curious about new event
    Ask,                 // Needs input or attention
    Rest,                // Sleep / low energy
    Dance,               // High energy, celebratory
    CheckIn,             // Reach out after silence
    ConversationalReply, // Respond to user using LLM
    ExplainError,        // Explain a compiler/runtime error using LLM
    CommentOnActivity,   // Comment on user's current window/activity using LLM
    SuggestCode,         // Provide a coding suggestion based on snippet
    Pace,                // Walk back and forth while thinking/debugging
    Wander,              // Walk aimlessly to stretch legs when idle
}

impl BehaviorKind {
    pub fn label(self) -> &'static str {
        match self {
            BehaviorKind::Observe => "Observe",
            BehaviorKind::Think => "Think",
            BehaviorKind::Wait => "Wait",
            BehaviorKind::Celebrate => "Celebrate",
            BehaviorKind::Comfort => "Comfort",
            BehaviorKind::Encourage => "Encourage",
            BehaviorKind::Warn => "Warn",
            BehaviorKind::Greet => "Greet",
            BehaviorKind::Investigate => "Investigate",
            BehaviorKind::Ask => "Ask",
            BehaviorKind::Rest => "Rest",
            BehaviorKind::Dance => "Dance",
            BehaviorKind::CheckIn => "CheckIn",
            BehaviorKind::ConversationalReply => "ConversationalReply",
            BehaviorKind::ExplainError => "ExplainError",
            BehaviorKind::CommentOnActivity => "CommentOnActivity",
            BehaviorKind::SuggestCode => "SuggestCode",
            BehaviorKind::Pace => "Pace",
            BehaviorKind::Wander => "Wander",
        }
    }

    pub fn all() -> &'static [BehaviorKind] {
        &[
            BehaviorKind::Observe,
            BehaviorKind::Think,
            BehaviorKind::Wait,
            BehaviorKind::Celebrate,
            BehaviorKind::Comfort,
            BehaviorKind::Encourage,
            BehaviorKind::Warn,
            BehaviorKind::Greet,
            BehaviorKind::Investigate,
            BehaviorKind::Ask,
            BehaviorKind::Rest,
            BehaviorKind::Dance,
            BehaviorKind::CheckIn,
            BehaviorKind::ConversationalReply,
            BehaviorKind::ExplainError,
            BehaviorKind::CommentOnActivity,
            BehaviorKind::SuggestCode,
            BehaviorKind::Pace,
            BehaviorKind::Wander,
        ]
    }

    /// Short key for memory tagging
    pub fn memory_tag(self) -> &'static str {
        match self {
            BehaviorKind::Observe => "behavior:observe",
            BehaviorKind::Think => "behavior:think",
            BehaviorKind::Wait => "behavior:wait",
            BehaviorKind::Celebrate => "behavior:celebrate",
            BehaviorKind::Comfort => "behavior:comfort",
            BehaviorKind::Encourage => "behavior:encourage",
            BehaviorKind::Warn => "behavior:warn",
            BehaviorKind::Greet => "behavior:greet",
            BehaviorKind::Investigate => "behavior:investigate",
            BehaviorKind::Ask => "behavior:ask",
            BehaviorKind::Rest => "behavior:rest",
            BehaviorKind::Dance => "behavior:dance",
            BehaviorKind::CheckIn => "behavior:checkin",
            BehaviorKind::ConversationalReply => "behavior:conversational_reply",
            BehaviorKind::ExplainError => "behavior:explain_error",
            BehaviorKind::CommentOnActivity => "behavior:comment_on_activity",
            BehaviorKind::SuggestCode => "behavior:suggest_code",
            BehaviorKind::Pace => "behavior:pace",
            BehaviorKind::Wander => "behavior:wander",
        }
    }
}
