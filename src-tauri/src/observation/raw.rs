use serde::{Deserialize, Serialize};

/// The single shared data type that all observers emit.
/// The Observation Layer NEVER interprets — it only reports facts.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum StreamKind {
    Stdout,
    Stderr,
}

#[derive(Debug, Clone, Serialize)]
pub enum RawObservation {
    // ── Process ─────────────────────────────────────────────────────────────
    ProcessStarted        { command: String },
    ProcessOutput         { stream: StreamKind, line: String },
    ProcessExited         { code: Option<i32> },
    ProcessSilent         { silent_secs: u64 },
    ProcessLongRunning    { elapsed_secs: u64 },
    ProcessTimedOut       { elapsed_secs: u64 },
    ProcessCancelled,
    ProcessSpawnFailed    { message: String },

    // ── System ──────────────────────────────────────────────────────────────
    CpuUsage              { percent: f32 },
    MemoryPressure        { used_mb: u64, total_mb: u64 },
    BatteryStatus         { percent: f32, charging: bool },
    NetworkUsage          { bytes_in: u64, bytes_out: u64 },

    // ── User Input ──────────────────────────────────────────────────────────
    UserIdleSeconds       { secs: u64 },
    UserResumed,

    // ── Time ────────────────────────────────────────────────────────────────
    ClockTick             { hour: u8 },

    // ── Environment ─────────────────────────────────────────────────────────
    ActiveWindowChanged   { title: String, app_name: String },
    FileSaved             { path: String, snippet: Option<String> },
    
    // ── Direct Chat ─────────────────────────────────────────────────────────
    UserMessage           { text: String },
    AiMessage             { text: String },

    // ── VS Code Integration ─────────────────────────────────────────────────
    IdeEvent              { payload: IdePayload },
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct IdePayload {
    pub r#type: String, // "active_file", "cursor", "diagnostic", "save", "terminal", "build"
    pub file: Option<String>,
    pub line: Option<u32>,
    pub content: Option<String>,
    pub severity: Option<String>,
    pub message: Option<String>,
    pub command: Option<String>,
    pub stdout: Option<String>,
    pub stderr: Option<String>,
    pub exit_code: Option<i32>,
}
