// Placeholder — WorldModel struct kept as a named reference in the Brain.
// All fields are directly passed via WorldInput in decision/scorer.rs.
// This module exists as a documentation anchor for the architecture.

/// The assembled world-state that the Brain sends to the Decision Engine.
/// Contains references to all subsystem snapshots at the moment of decision.
pub struct WorldModelRef {
    /// Reminder of what WorldInput contains:
    /// - context: &ContextSnapshot
    /// - emotion: &EmotionalState
    /// - memory: &MemoryBank
    /// - needs: &NeedsEngine
    /// - personality: &PersonalityProfile
    _marker: (),
}
