pub mod candidate;
pub mod scorer;

pub use candidate::BehaviorCandidate;
pub use scorer::WorldInput;

use crate::behavior::BehaviorKind;
use scorer::score;

#[derive(Debug, Clone)]
pub struct DecisionResult {
    pub behavior: BehaviorKind,
    pub weight:   f32,
}

/// The Decision Engine. Generates all candidates, scores each,
/// and returns the highest-weighted behavior.
/// No if/else chains — pure weighted scoring.
pub struct DecisionEngine;

impl DecisionEngine {
    pub fn decide(world: WorldInput<'_>) -> DecisionResult {
        let mut scored: Vec<(BehaviorKind, f32)> = BehaviorKind::all()
            .iter()
            .map(|&b| (b, score(b, &world)))
            .collect();

        // Sort descending by weight
        scored.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));

        let (behavior, weight) = scored[0];

        DecisionResult { behavior, weight }
    }
}
