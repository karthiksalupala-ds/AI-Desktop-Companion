pub mod long_term;
pub mod session;
pub mod short_term;
pub mod task;
pub use long_term::LongTermMemory;
pub use session::SessionMemory;
pub use short_term::{MemoryEvent, ShortTermMemory};
pub use task::{TaskState, TaskStateUpdate};

/// Unified memory bank owning all three memory stores.
pub struct MemoryBank {
    pub short:   ShortTermMemory,
    pub session: SessionMemory,
    pub long:    LongTermMemory,
}

impl MemoryBank {
    pub fn new() -> Self {
        Self {
            short:   ShortTermMemory::new(),
            session: SessionMemory::new(),
            long:    LongTermMemory::load(),
        }
    }

    /// Record an event tag in short-term memory
    pub fn record(&mut self, kind: &str, data: &str) {
        self.short.push(MemoryEvent::new(kind, data));
    }

    /// Save long-term memory at session end
    pub fn on_session_end(&mut self) {
        self.long.total_sessions += 1;
        self.long.total_builds += self.session.build_count;
        self.long.save();
    }
}
