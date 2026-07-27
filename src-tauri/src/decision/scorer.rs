use crate::behavior::BehaviorKind;
use crate::context::signal::ContextSignal;
use crate::context::WorldState;
use crate::emotion::state::{EmotionalState, Mood};
use crate::memory::MemoryBank;
use crate::needs::NeedsEngine;
use crate::personality::PersonalityProfile;

/// Input snapshot assembled by the Brain before each decision cycle.
pub struct WorldInput<'a> {
    pub context:     &'a WorldState,
    pub emotion:     &'a EmotionalState,
    pub memory:      &'a MemoryBank,
    pub needs:       &'a NeedsEngine,
    pub personality: &'a PersonalityProfile,
}

/// Compute the total weight for a behavior candidate.
/// weight = context + emotion + personality + need - memory_penalty + jitter
pub fn score(behavior: BehaviorKind, world: &WorldInput<'_>) -> f32 {
    let ctx  = context_score(behavior, world);
    let emo  = emotion_score(behavior, world.emotion);
    let pers = personality_score(behavior, world.personality);
    let need = need_score(behavior, world.needs);
    let mem  = memory_penalty(behavior, world.memory);

    let base = ctx + emo + pers + need - mem;
    let jitter = (rand::random::<f32>() * 0.10) - 0.05;
    (base + jitter).max(0.0)
}

// ── Context Score ────────────────────────────────────────────────────────────

fn context_score(behavior: BehaviorKind, world: &WorldInput<'_>) -> f32 {
    let signals = &world.context.active_signals;
    let mut total: f32 = 0.0;

    for signal in signals {
        total += match (behavior, signal) {
            // Build events
            (BehaviorKind::Celebrate,   ContextSignal::BuildSucceeded) => {
                if !world.memory.session.celebrated_this_build { 0.90 } else { 0.0 }
            },
            (BehaviorKind::Encourage,   ContextSignal::BuildInProgress)          => 0.35,
            (BehaviorKind::Observe,     ContextSignal::BuildInProgress)          => 0.55,
            (BehaviorKind::Think,       ContextSignal::BuildInProgress)          => 0.40,
            (BehaviorKind::ExplainError, ContextSignal::BuildFailed { .. })      => 1.00, // Highly favored
            (BehaviorKind::Warn,        ContextSignal::BuildFailed { .. })       => 0.50,
            (BehaviorKind::Comfort,     ContextSignal::BuildFailed { count })
                if count >= &2                                                    => 0.75,
            (BehaviorKind::Comfort,     ContextSignal::BuildFailed { .. })       => 0.40,
            (BehaviorKind::Comfort,     ContextSignal::UserFrustrated { .. })    => 0.60,
            (BehaviorKind::Investigate, ContextSignal::BuildFailed { .. })       => 0.30,

            // User presence
            (BehaviorKind::CheckIn,     ContextSignal::UserIsAway { .. })        => 0.65,
            (BehaviorKind::Rest,        ContextSignal::UserIsAway { .. })        => 0.30,
            (BehaviorKind::Greet,       ContextSignal::UserActive)               => 0.55,
            (BehaviorKind::Greet,       ContextSignal::NewActivity)              => 0.30,
            (BehaviorKind::Wait,        ContextSignal::UserIsFocused { .. })     => 0.55,

            // System state
            (BehaviorKind::Think,       ContextSignal::ProcessStuck)             => 0.50,
            (BehaviorKind::Warn,        ContextSignal::ProcessStuck)             => 0.30,
            (BehaviorKind::Investigate, ContextSignal::NewActivity)              => 0.50,

            // Time of day
            (BehaviorKind::Rest,        ContextSignal::LateNight)                => 0.55,
            (BehaviorKind::Rest,        ContextSignal::EarlyMorning)             => 0.40,

            // New LLM Behaviors
            (BehaviorKind::ConversationalReply, ContextSignal::UserChat { .. })  => 2.00,
            (BehaviorKind::SuggestCode,       ContextSignal::WritingCode { snippet: Some(_), .. }) => 1.10,
            (BehaviorKind::SuggestCode,       ContextSignal::Coding)                 => 0.45,
            (BehaviorKind::SuggestCode,       ContextSignal::WritingCode { snippet: None, .. })    => 0.0,
            (BehaviorKind::CommentOnActivity, ContextSignal::WritingCode { .. }) => 0.85,
            (BehaviorKind::Think,             ContextSignal::WritingCode { .. }) => 0.50,
            (BehaviorKind::CommentOnActivity, ContextSignal::Coding)             => 0.60,
            (BehaviorKind::Observe,           ContextSignal::Coding)             => 0.45,
            (BehaviorKind::CommentOnActivity, ContextSignal::UsingTerminal)      => 0.65,
            (BehaviorKind::Investigate,       ContextSignal::UsingTerminal)      => 0.50,
            (BehaviorKind::CommentOnActivity, ContextSignal::BrowsingWeb)        => 0.55,

            _ => 0.0,
        };
    }

    total.min(1.50)
}

// ── Emotion Score ────────────────────────────────────────────────────────────

fn emotion_score(behavior: BehaviorKind, emo: &EmotionalState) -> f32 {
    let i = emo.intensity;
    match (behavior, emo.mood) {
        (BehaviorKind::Dance,     Mood::Excited)           => 0.60 * i,
        (BehaviorKind::Celebrate, Mood::Happy | Mood::Excited) => 0.50 * i,
        (BehaviorKind::Rest,      Mood::Tired)             => 0.55 * i,
        (BehaviorKind::Comfort,   Mood::Concerned)         => 0.45 * i,
        (BehaviorKind::Think,     Mood::Curious)           => 0.45 * i,
        (BehaviorKind::CheckIn,   Mood::Lonely)            => 0.55 * i,
        (BehaviorKind::Wait,      Mood::Focused)           => 0.40 * i,
        (BehaviorKind::Warn,      Mood::Concerned)         => 0.35 * i,
        (BehaviorKind::Investigate, Mood::Curious)         => 0.40 * i,
        (BehaviorKind::Observe,   Mood::Curious)           => 0.30 * i,
        _ => 0.0,
    }
}

// ── Personality Score ────────────────────────────────────────────────────────

fn personality_score(behavior: BehaviorKind, p: &PersonalityProfile) -> f32 {
    match behavior {
        BehaviorKind::Celebrate =>
            p.playfulness * 0.30 + p.energy * 0.20,
        BehaviorKind::Dance =>
            p.playfulness * 0.10 + p.energy * 0.10, // Dance is now extremely rare
        BehaviorKind::Think | BehaviorKind::Investigate =>
            p.curiosity * 0.30,
        BehaviorKind::Greet | BehaviorKind::CheckIn | BehaviorKind::Ask =>
            p.talkativeness * 0.25 + p.empathy * 0.15,
        BehaviorKind::Comfort =>
            p.empathy * 0.35,
        BehaviorKind::Encourage =>
            p.empathy * 0.20 + p.talkativeness * 0.10,
        BehaviorKind::Wait =>
            p.patience * 0.20,
        BehaviorKind::Rest =>
            (1.0 - p.energy) * 0.20,
        BehaviorKind::Observe =>
            p.curiosity * 0.20,
        _ => 0.0,
    }
}

// ── Needs Score ──────────────────────────────────────────────────────────────

fn need_score(behavior: BehaviorKind, needs: &NeedsEngine) -> f32 {
    let deficit = |v: f32| (1.0 - v).max(0.0);
    let mut score: f32 = 0.0;

    match behavior {
        BehaviorKind::Rest =>
            score += deficit(needs.rest.value) * 0.50 + deficit(needs.energy.value) * 0.30,
        BehaviorKind::Dance | BehaviorKind::Celebrate =>
            score += deficit(needs.activity.value) * 0.40,
        BehaviorKind::Greet | BehaviorKind::CheckIn | BehaviorKind::Ask =>
            score += deficit(needs.social.value) * 0.40 + deficit(needs.attention.value) * 0.30,
        BehaviorKind::Think | BehaviorKind::Investigate | BehaviorKind::Observe =>
            score += deficit(needs.curiosity.value) * 0.40,
        BehaviorKind::Encourage | BehaviorKind::Comfort =>
            score += deficit(needs.social.value) * 0.20,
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
    if behavior == BehaviorKind::ConversationalReply || behavior == BehaviorKind::CommentOnActivity || behavior == BehaviorKind::SuggestCode {
        let recent_chats = memory.short.count_recent(behavior.memory_tag()) as f32;
        penalty += recent_chats * 1.20; // Penalize repeats, allowing ~2 per 5 mins
    }

    // Short-term recency penalty for all other behaviors
    let recent = memory.short.count_recent(behavior.memory_tag()) as f32;
    penalty += (recent * 0.20).min(0.60);

    penalty
}
