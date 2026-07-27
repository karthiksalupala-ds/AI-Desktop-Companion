use crate::behavior::BehaviorKind;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct BehaviorCandidate {
    pub behavior: BehaviorKind,
}

impl BehaviorCandidate {
    pub fn new(behavior: BehaviorKind) -> Self {
        Self { behavior }
    }
}
