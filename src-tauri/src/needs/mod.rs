pub mod need;

pub use need::{Need, NeedKind};

use crate::behavior::BehaviorKind;
use serde::Serialize;
use std::time::Instant;

/// Manages all six internal needs and their decay over time.
/// Needs influence decision making — they don't make decisions themselves.
pub struct NeedsEngine {
    pub rest:      Need,
    pub attention: Need,
    pub curiosity: Need,
    pub activity:  Need,
    pub social:    Need,
    pub energy:    Need,
    last_tick:     Instant,
}

impl NeedsEngine {
    pub fn new() -> Self {
        Self {
            rest:      Need { kind: NeedKind::Rest,      value: 0.85, decay_per_sec: 0.0008, urgent_below: 0.15 },
            attention: Need { kind: NeedKind::Attention, value: 0.80, decay_per_sec: 0.0005, urgent_below: 0.20 },
            curiosity: Need { kind: NeedKind::Curiosity, value: 0.70, decay_per_sec: 0.0003, urgent_below: 0.25 },
            activity:  Need { kind: NeedKind::Activity,  value: 0.75, decay_per_sec: 0.0006, urgent_below: 0.20 },
            social:    Need { kind: NeedKind::Social,    value: 0.80, decay_per_sec: 0.0004, urgent_below: 0.30 },
            energy:    Need { kind: NeedKind::Energy,    value: 0.80, decay_per_sec: 0.0003, urgent_below: 0.15 },
            last_tick: Instant::now(),
        }
    }

    /// Decay all needs. Returns list of newly urgent NeedKinds.
    pub fn tick(&mut self) -> Vec<NeedKind> {
        let delta = self.last_tick.elapsed().as_secs_f32();
        self.last_tick = Instant::now();

        let mut newly_urgent = Vec::new();

        macro_rules! check_need {
            ($need:expr) => {{
                let was_urgent = $need.is_urgent();
                $need.decay(delta);
                if !was_urgent && $need.is_urgent() {
                    newly_urgent.push($need.kind);
                }
            }};
        }

        check_need!(self.rest);
        check_need!(self.attention);
        check_need!(self.curiosity);
        check_need!(self.activity);
        check_need!(self.social);
        check_need!(self.energy);

        newly_urgent
    }

    /// Replenish needs satisfied by the chosen behavior
    pub fn replenish_for_behavior(&mut self, behavior: BehaviorKind) {
        match behavior {
            BehaviorKind::Rest => {
                self.rest.restore(0.30);
                self.energy.restore(0.20);
            }
            BehaviorKind::Dance | BehaviorKind::Celebrate => {
                self.activity.restore(0.40);
                self.energy.restore(-0.10); // drains a little
            }
            BehaviorKind::Greet | BehaviorKind::CheckIn | BehaviorKind::Ask => {
                self.social.restore(0.30);
                self.attention.restore(0.20);
            }
            BehaviorKind::Investigate | BehaviorKind::Observe | BehaviorKind::Think => {
                self.curiosity.restore(0.30);
            }
            BehaviorKind::Encourage | BehaviorKind::Comfort => {
                self.social.restore(0.20);
            }
            _ => {}
        }
    }

    pub fn snapshot(&self) -> NeedsSnapshot {
        NeedsSnapshot {
            rest:      self.rest.value,
            attention: self.attention.value,
            curiosity: self.curiosity.value,
            activity:  self.activity.value,
            social:    self.social.value,
            energy:    self.energy.value,
        }
    }
}

/// Serializable snapshot for emitting to the frontend HUD
#[derive(Debug, Clone, Serialize)]
pub struct NeedsSnapshot {
    pub rest:      f32,
    pub attention: f32,
    pub curiosity: f32,
    pub activity:  f32,
    pub social:    f32,
    pub energy:    f32,
}
