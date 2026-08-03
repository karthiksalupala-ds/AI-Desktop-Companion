use serde::{Deserialize, Serialize};

/// Human-readable interpretation of raw observations.
/// The Context Layer converts facts → meaning. It NEVER decides.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum ContextSignal {
    UserIsFocused       { confidence: f32 },
    UserIsAway          { duration_secs: u64 },
    BuildInProgress     { id: u64 },
    BuildSucceeded      { id: u64 },
    BuildFailed         { id: u64, count: u32 },
    UserFrustrated      { confidence: f32 },
    SystemUnderLoad     { cpu_percent: f32 },
    LateNight,
    EarlyMorning,
    ProcessStuck,
    LongSession         { hours: f32 },
    NewActivity,
    Silence,
    UserActive,
    
    // ── Agency Signals ──────────────────────────────────────────────────────
    Coding { app_name: String, title: String },
    UsingTerminal,
    BrowsingWeb,
    WritingCode         { file: String, snippet: Option<String> },
    UserChat            { text: String },
    AiChat              { text: String },
    MemoryUpdate        { payload: crate::memory::task::TaskStateUpdate },
    StateTransition     { next_state: crate::memory::session::JarvisState },
}
