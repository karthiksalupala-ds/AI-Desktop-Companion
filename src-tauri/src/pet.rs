use crate::event_detector::{CompanionEvent, CompanionEventKind};
use serde::Serialize;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum PetState {
    Idle,
    Sleeping,
    Watching,
    Thinking,
    Talking,
    Walking,
    Alerting,
    Celebrating,
    Happy,
}

#[derive(Debug, Clone, Serialize)]
pub struct PetSnapshot {
    pub state: PetState,
    pub message: String,
    pub active: bool,
}

pub struct Pet {
    state: PetState,
    message: String,
    active: bool,
}

impl Pet {
    pub fn new() -> Self {
        Self {
            state: PetState::Sleeping,
            message: "Sleeping".to_string(),
            active: false,
        }
    }

    pub fn state(&self) -> PetState {
        self.state
    }

    pub fn snapshot(&self) -> PetSnapshot {
        PetSnapshot {
            state: self.state,
            message: self.message.clone(),
            active: self.active,
        }
    }

    pub fn apply_event(&mut self, event: &CompanionEvent) -> PetSnapshot {
        self.state = match event.kind {
            CompanionEventKind::TaskStarted => PetState::Watching,
            CompanionEventKind::TaskCompleted => PetState::Celebrating,
            CompanionEventKind::ErrorOccurred
            | CompanionEventKind::ConfirmationRequired
            | CompanionEventKind::ProcessStuck => PetState::Alerting,
            CompanionEventKind::LongRunning => PetState::Thinking,
        };

        self.active = !matches!(event.kind, CompanionEventKind::TaskCompleted);
        self.message = message_for_event(event.kind).to_string();

        self.snapshot()
    }

    pub fn set_talking(&mut self) -> PetSnapshot {
        self.state = PetState::Talking;
        self.message = "Talking".to_string();
        self.snapshot()
    }

    pub fn settle_after_speech(&mut self, previous: PetState) -> PetSnapshot {
        self.state = match previous {
            PetState::Celebrating | PetState::Alerting => previous,
            PetState::Talking => PetState::Watching,
            other => other,
        };

        self.message = message_for_state(self.state).to_string();
        self.snapshot()
    }

    pub fn sleep(&mut self) -> PetSnapshot {
        self.state = PetState::Sleeping;
        self.message = "Sleeping".to_string();
        self.active = false;
        self.snapshot()
    }
}

fn message_for_event(kind: CompanionEventKind) -> &'static str {
    match kind {
        CompanionEventKind::TaskStarted => "Watching",
        CompanionEventKind::TaskCompleted => "Complete",
        CompanionEventKind::ErrorOccurred => "Needs attention",
        CompanionEventKind::ConfirmationRequired => "Waiting for you",
        CompanionEventKind::LongRunning => "Still working",
        CompanionEventKind::ProcessStuck => "Possibly stuck",
    }
}

fn message_for_state(state: PetState) -> &'static str {
    match state {
        PetState::Idle => "Idle",
        PetState::Sleeping => "Sleeping",
        PetState::Watching => "Watching",
        PetState::Thinking => "Thinking",
        PetState::Talking => "Talking",
        PetState::Walking => "Walking",
        PetState::Alerting => "Needs attention",
        PetState::Celebrating | PetState::Happy => "Complete",
    }
}
