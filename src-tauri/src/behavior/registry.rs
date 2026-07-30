use super::BehaviorKind;
use crate::speech::intent::SpeechIntent;

/// The output of the Behavior Layer.
/// Describes WHAT to do, not HOW to animate or speak.
#[derive(Debug, Clone)]
pub struct BehaviorResult {
    pub duration_secs: f32,
    /// Optional key written to session memory to prevent repetition
    pub memory_tag: Option<&'static str>,
}

/// Maps each BehaviorKind to its full execution result.
/// Pure function — no state, no side effects.
pub struct BehaviorRegistry;

impl BehaviorRegistry {
    pub fn execute(behavior: BehaviorKind) -> BehaviorResult {
        match behavior {
            BehaviorKind::Think => BehaviorResult {
                duration_secs: 4.0,
                memory_tag: None,
            },
            BehaviorKind::Observe => BehaviorResult {
                duration_secs: 3.0,
                memory_tag: None,
            },
            BehaviorKind::Wait => BehaviorResult {
                duration_secs: 5.0,
                memory_tag: None,
            },
            BehaviorKind::Celebrate => BehaviorResult {
                duration_secs: 4.0,
                memory_tag: Some("celebrated_build"),
            },
            BehaviorKind::Comfort => BehaviorResult {
                duration_secs: 4.0,
                memory_tag: Some("comforted"),
            },
            BehaviorKind::Encourage => BehaviorResult {
                duration_secs: 3.0,
                memory_tag: None,
            },
            BehaviorKind::Warn => BehaviorResult {
                duration_secs: 4.0,
                memory_tag: None,
            },
            BehaviorKind::Greet => BehaviorResult {
                duration_secs: 3.0,
                memory_tag: Some("greeted"),
            },
            BehaviorKind::Investigate => BehaviorResult {
                duration_secs: 4.0,
                memory_tag: None,
            },
            BehaviorKind::Ask => BehaviorResult {
                duration_secs: 3.0,
                memory_tag: None,
            },
            BehaviorKind::Rest => BehaviorResult {
                duration_secs: 8.0,
                memory_tag: None,
            },
            BehaviorKind::Dance => BehaviorResult {
                duration_secs: 5.0,
                memory_tag: None,
            },
            BehaviorKind::CheckIn => BehaviorResult {
                duration_secs: 3.0,
                memory_tag: None,
            },
            BehaviorKind::ConversationalReply => BehaviorResult {
                duration_secs: 1.0, // Controlled dynamically by actual speech duration
                memory_tag: None,
            },
            BehaviorKind::ExplainError => BehaviorResult {
                duration_secs: 1.0,
                memory_tag: Some("explained_error"),
            },
            BehaviorKind::CommentOnActivity => BehaviorResult {
                duration_secs: 1.0,
                memory_tag: None,
            },
            BehaviorKind::SuggestCode => BehaviorResult {
                duration_secs: 1.0,
                memory_tag: None,
            },
            BehaviorKind::Pace => BehaviorResult {
                duration_secs: 8.0,
                memory_tag: Some("paced"),
            },
            BehaviorKind::Wander => BehaviorResult {
                duration_secs: 6.0,
                memory_tag: Some("wandered"),
            },
        }
    }
}
