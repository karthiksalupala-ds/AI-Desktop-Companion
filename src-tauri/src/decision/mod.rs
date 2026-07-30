pub mod candidate;
pub mod scorer;

pub use candidate::BehaviorCandidate;
pub use scorer::{WorldInput, score, calculate_reaction_threshold};

use crate::behavior::BehaviorKind;

#[derive(Debug, Clone)]
pub struct DecisionResult {
    pub behavior: BehaviorKind,
    pub weight:   f32,
    pub explanation: String,
}

pub struct DecisionEngine;

impl DecisionEngine {
    pub fn decide(world: WorldInput<'_>) -> Option<DecisionResult> {
        let mut scored: Vec<(BehaviorKind, f32)> = BehaviorKind::all()
            .iter()
            .map(|&b| (b, score(b, &world)))
            .collect();

        // Sort descending by weight
        scored.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));

        let (behavior, weight) = scored[0];
        let threshold = calculate_reaction_threshold(&world);

        if weight >= threshold {
            let explanation = format!(
                "Reason: User intent is '{:?}', score {:.2} >= threshold {:.2}. Selected {:?}.", 
                world.context.current_intent, weight, threshold, behavior
            );
            Some(DecisionResult { behavior, weight, explanation })
        } else {
            None
        }
    }
}
