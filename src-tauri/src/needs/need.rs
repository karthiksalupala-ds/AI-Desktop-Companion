#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum NeedKind {
    Rest,
    Attention,
    Curiosity,
    Activity,
    Social,
    Energy,
}

impl NeedKind {
    pub fn label(self) -> &'static str {
        match self {
            NeedKind::Rest      => "Rest",
            NeedKind::Attention => "Attention",
            NeedKind::Curiosity => "Curiosity",
            NeedKind::Activity  => "Activity",
            NeedKind::Social    => "Social",
            NeedKind::Energy    => "Energy",
        }
    }
}

/// A single internal need with its current satiation level.
/// Needs continuously decay and influence the Decision Engine.
#[derive(Debug, Clone)]
pub struct Need {
    pub kind:          NeedKind,
    /// Current satiation: 1.0 = fully satisfied, 0.0 = completely starved
    pub value:         f32,
    /// How fast satiation decays per second
    pub decay_per_sec: f32,
    /// Threshold below which BrainTrigger::NeedThresholdCrossed fires
    pub urgent_below:  f32,
}

impl Need {
    pub fn is_urgent(&self) -> bool {
        self.value < self.urgent_below
    }

    pub fn decay(&mut self, delta_secs: f32) {
        self.value = (self.value - self.decay_per_sec * delta_secs).max(0.0);
    }

    pub fn restore(&mut self, amount: f32) {
        self.value = (self.value + amount).clamp(0.0, 1.0);
    }
}
