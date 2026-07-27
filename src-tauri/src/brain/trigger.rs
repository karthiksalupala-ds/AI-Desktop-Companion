use crate::context::signal::ContextSignal;
use crate::needs::need::NeedKind;

/// Events that wake the Brain from sleep.
/// The Brain ONLY wakes on these — it never polls.
#[derive(Debug, Clone)]
pub enum BrainTrigger {
    /// A significant context signal arrived (e.g., build succeeded)
    ContextChanged(ContextSignal),
    /// A need dropped below its urgent threshold
    NeedThresholdCrossed(NeedKind),
    /// The internal slow-tick timer fired (background heartbeat)
    SlowTimer,
    /// User manually interacted with the companion (poke, click)
    UserPoked,
    /// Received a user activity report from the frontend
    UserActivityReport { idle_secs: u64 },
}
