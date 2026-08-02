use crate::behavior::BehaviorKind;
use crate::context::signal::ContextSignal;
use crate::context::Intent;
use crate::context::WorldState;
use crate::emotion::state::{EmotionalState, Mood};
use crate::memory::MemoryBank;
use crate::needs::NeedsEngine;
use crate::personality::PersonalityProfile;

/// Input snapshot assembled by the Brain before each decision cycle.
pub struct WorldInput<'a> {
    pub context: &'a WorldState,
    pub emotion: &'a EmotionalState,
    pub memory: &'a MemoryBank,
    pub needs: &'a NeedsEngine,
    pub personality: &'a PersonalityProfile,
}

/// Compute the total weight for a behavior candidate.
/// weight = context + emotion + personality + need - memory_penalty + jitter
pub fn score(behavior: BehaviorKind, world: &WorldInput<'_>) -> f32 {
    let ctx = intent_score(behavior, world);
    let emo = emotion_score(behavior, world.emotion);
    let pers = personality_score(behavior, world.personality);
    let need = need_score(behavior, world.needs);
    let mem = memory_penalty(behavior, world.memory);

    let base = ctx + emo + pers + need - mem;
    base.max(0.0)
}

pub fn calculate_reaction_threshold(world: &WorldInput<'_>) -> f32 {
    match world.context.current_intent {
        Intent::DeeplyFocused => 1.8,
        Intent::Debugging => 1.2,
        Intent::Frustrated => 0.8,
        Intent::Idle => 0.5,
        Intent::Chatting => 0.1,
        Intent::Learning => 1.0,
        Intent::CompletedTask => 0.4,
        Intent::NeedsEncouragement => 0.6,
        Intent::Active => 0.8,
        Intent::None => 1.5,
    }
}

// ── Context Score ────────────────────────────────────────────────────────────

fn intent_score(behavior: BehaviorKind, world: &WorldInput<'_>) -> f32 {
    let intent = &world.context.current_intent;

    // We still peek at signals for highly specific logic if needed, but primarily score on intent
    let mut total: f32 = match (behavior, intent) {
        (BehaviorKind::ExplainError, Intent::Debugging) => 1.5,
        (BehaviorKind::ExplainError, Intent::Frustrated) => 1.0,
        (BehaviorKind::Encourage, Intent::Frustrated) => 1.2,
        (BehaviorKind::Encourage, Intent::NeedsEncouragement) => 1.5,
        (BehaviorKind::Comfort, Intent::Frustrated) => 1.5,
        (BehaviorKind::Observe, Intent::DeeplyFocused) => 0.5,
        (BehaviorKind::Wait, Intent::DeeplyFocused) => 0.8,
        (BehaviorKind::ConversationalReply, Intent::Chatting) => 2.5,
        (BehaviorKind::SuggestCode, Intent::Debugging) => 1.0,
        (BehaviorKind::SuggestCode, Intent::Active) => 0.8,
        (BehaviorKind::Celebrate, Intent::CompletedTask) => {
            if let Some(last) = world.memory.session.last_celebrated_build_id {
                if world.context.current_build_id <= last {
                    return 0.0;
                }
            }
            2.0
        },
        (BehaviorKind::Investigate, Intent::Active) => 0.5,
        (BehaviorKind::CheckIn, Intent::Idle) => 1.0,
        (BehaviorKind::Rest, Intent::Idle) => 0.8,
        (BehaviorKind::Pace, Intent::DeeplyFocused) => 1.5,
        (BehaviorKind::Pace, Intent::Debugging) => 1.3,
        (BehaviorKind::Wander, Intent::Idle) => 1.2,
        (BehaviorKind::CommentOnActivity, Intent::Active) => 1.0,
        (BehaviorKind::CommentOnActivity, Intent::DeeplyFocused) => 0.6,
        _ => 0.0,
    };

    // Keep some signal modifiers for very specific reactions
    let signals = &world.context.active_signals;
    for signal in signals {
        total += match (behavior, signal) {
            (
                BehaviorKind::SuggestCode,
                ContextSignal::WritingCode {
                    snippet: Some(_), ..
                },
            ) => 0.5,
            (BehaviorKind::ConversationalReply, ContextSignal::UserChat { .. }) => 1.5,
            _ => 0.0,
        };
    }

    total.min(2.50)
}

// ── Emotion Score ────────────────────────────────────────────────────────────

fn emotion_score(behavior: BehaviorKind, emo: &EmotionalState) -> f32 {
    let i = emo.intensity;
    match (behavior, emo.mood) {
        (BehaviorKind::Dance, Mood::Excited) => 0.60 * i,
        (BehaviorKind::Celebrate, Mood::Happy | Mood::Excited) => 0.50 * i,
        (BehaviorKind::Rest, Mood::Tired) => 0.55 * i,
        (BehaviorKind::Comfort, Mood::Concerned) => 0.45 * i,
        (BehaviorKind::Think, Mood::Curious) => 0.45 * i,
        (BehaviorKind::CheckIn, Mood::Lonely) => 0.55 * i,
        (BehaviorKind::Wait, Mood::Focused) => 0.40 * i,
        (BehaviorKind::Warn, Mood::Concerned) => 0.35 * i,
        (BehaviorKind::Investigate, Mood::Curious) => 0.40 * i,
        (BehaviorKind::Observe, Mood::Curious) => 0.30 * i,
        (BehaviorKind::Pace, Mood::Focused | Mood::Concerned) => 0.50 * i,
        (BehaviorKind::Wander, Mood::Neutral | Mood::Lonely) => 0.40 * i,
        _ => 0.0,
    }
}

// ── Personality Score ────────────────────────────────────────────────────────

fn personality_score(behavior: BehaviorKind, p: &PersonalityProfile) -> f32 {
    match behavior {
        BehaviorKind::Celebrate => p.playfulness * 0.30 + p.energy * 0.20,
        BehaviorKind::Dance => p.playfulness * 0.10 + p.energy * 0.10, // Dance is now extremely rare
        BehaviorKind::Think | BehaviorKind::Investigate | BehaviorKind::Pace => p.curiosity * 0.30,
        BehaviorKind::Greet | BehaviorKind::CheckIn | BehaviorKind::Ask => {
            p.talkativeness * 0.25 + p.empathy * 0.15
        }
        BehaviorKind::Comfort => p.empathy * 0.35,
        BehaviorKind::Encourage => p.empathy * 0.20 + p.talkativeness * 0.10,
        BehaviorKind::Wait => p.patience * 0.20,
        BehaviorKind::Rest => (1.0 - p.energy) * 0.20,
        BehaviorKind::Observe => p.curiosity * 0.20,
        BehaviorKind::Wander => p.energy * 0.30 + p.curiosity * 0.15,
        _ => 0.0,
    }
}

// ── Needs Score ──────────────────────────────────────────────────────────────

fn need_score(behavior: BehaviorKind, needs: &NeedsEngine) -> f32 {
    let deficit = |v: f32| (1.0 - v).max(0.0);
    let mut score: f32 = 0.0;

    match behavior {
        BehaviorKind::Rest => {
            score += deficit(needs.rest.value) * 0.50 + deficit(needs.energy.value) * 0.30
        }
        BehaviorKind::Dance | BehaviorKind::Celebrate => {
            score += deficit(needs.activity.value) * 0.40
        }
        BehaviorKind::Greet | BehaviorKind::CheckIn | BehaviorKind::Ask => {
            score += deficit(needs.social.value) * 0.40 + deficit(needs.attention.value) * 0.30
        }
        BehaviorKind::Think | BehaviorKind::Investigate | BehaviorKind::Observe => {
            score += deficit(needs.curiosity.value) * 0.40
        }
        BehaviorKind::Encourage | BehaviorKind::Comfort => {
            score += deficit(needs.social.value) * 0.20
        }
        _ => {}
    }

    score.min(0.80)
}

// ── Memory Penalty ───────────────────────────────────────────────────────────

fn memory_penalty(behavior: BehaviorKind, memory: &MemoryBank) -> f32 {
    let mut penalty: f32 = 0.0;

    // Session-level dedup: strong penalty for already-done-once behaviors
    if behavior == BehaviorKind::Greet && memory.session.greeted_today {
        penalty += 0.80;
    }
    if behavior == BehaviorKind::Celebrate && memory.session.celebrated_this_build {
        penalty += 0.80;
    }
    if behavior == BehaviorKind::Comfort && memory.session.comforted_after_fail {
        penalty += 0.40;
    }

    // Heavy penalty for LLM chatting so it doesn't spam while the context signal is active
    if behavior == BehaviorKind::ConversationalReply
        || behavior == BehaviorKind::CommentOnActivity
        || behavior == BehaviorKind::SuggestCode
        || behavior == BehaviorKind::ExplainError
    {
        let recent_chats = memory.short.count_recent(behavior.memory_tag()) as f32;
        if recent_chats >= 1.0 {
            penalty += 1.5; // Prevent immediate spam, but let it speak again after memory decays
        }
    }

    // Short-term recency penalty for all other behaviors
    let recent = memory.short.count_recent(behavior.memory_tag()) as f32;
    penalty += (recent * 0.20).min(0.60);

    penalty
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_intent_scoring_celebrate() {
        let mut context = WorldState::new();
        context.current_intent = Intent::CompletedTask;
        
        let emo = EmotionalState::default();
        let memory = MemoryBank::new();
        let needs = NeedsEngine::new();
        let personality = PersonalityProfile::default();
        
        let input = WorldInput {
            context: &context,
            emotion: &emo,
            memory: &memory,
            needs: &needs,
            personality: &personality,
        };
        
        let s = score(BehaviorKind::Celebrate, &input);
        assert!(s > 1.5, "Score was {}", s);
    }
}
