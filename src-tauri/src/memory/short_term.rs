use std::collections::VecDeque;
use std::time::{Duration, Instant};

const MAX_EVENTS: usize = 50;
const TTL: Duration = Duration::from_secs(5 * 60); // 5-minute rolling window

#[derive(Debug, Clone)]
pub struct MemoryEvent {
    pub kind:      String,
    pub data:      String,
    timestamp: Instant,
}

impl MemoryEvent {
    pub fn new(kind: impl Into<String>, data: impl Into<String>) -> Self {
        Self {
            kind:      kind.into(),
            data:      data.into(),
            timestamp: Instant::now(),
        }
    }

    fn is_expired(&self) -> bool {
        self.timestamp.elapsed() > TTL
    }
}

/// Ring buffer of recent events with automatic TTL expiration.
pub struct ShortTermMemory {
    events: VecDeque<MemoryEvent>,
}

impl ShortTermMemory {
    pub fn new() -> Self {
        Self {
            events: VecDeque::with_capacity(MAX_EVENTS),
        }
    }

    pub fn push(&mut self, event: MemoryEvent) {
        self.events.retain(|e| !e.is_expired());
        if self.events.len() >= MAX_EVENTS {
            self.events.pop_front();
        }
        self.events.push_back(event);
    }

    pub fn contains_recent(&self, kind: &str) -> bool {
        self.events.iter().any(|e| e.kind == kind && !e.is_expired())
    }

    pub fn count_recent(&self, kind: &str) -> usize {
        self.events.iter().filter(|e| e.kind == kind && !e.is_expired()).count()
    }
}
