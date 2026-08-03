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
    ActiveWindowChanged   { 
        title: String, 
        app_name: String,
        window_x: i32,
        window_y: i32,
        window_width: i32,
        window_height: i32,
    },
    FileSaved             { path: String, snippet: Option<String> },
    
    // ── Direct Chat ─────────────────────────────────────────────────────────
    UserMessage           { text: String },
    AiMessage             { text: String },

    // ── VS Code Integration ─────────────────────────────────────────────────
    IdeEvent              { payload: IdePayload },

    // ── New Fused Sensors (Scaffolded) ──────────────────────────────────────
    ClipboardCopied       { text_snippet: Option<String> },
    BrowserNavigated      { url: String, title: String },
    NotificationReceived  { app: String, summary: String },
    AccessibilityEvent    { element: String, action: String },
    TerminalOutput        { window: String, snippet: String },
    MemoryUpdate          { payload: String }, // JSON string of TaskStateUpdate
    StateTransition       { next_state: String }, // "Observing", "Engaged", etc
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

pub fn obs_kind_label(obs: &RawObservation) -> &'static str {
    match obs {
        RawObservation::ProcessStarted { .. }     => "ProcessStarted",
        RawObservation::ProcessOutput { .. }      => "ProcessOutput",
        RawObservation::ProcessExited { .. }      => "ProcessExited",
        RawObservation::ProcessSilent { .. }      => "ProcessSilent",
        RawObservation::ProcessLongRunning { .. } => "ProcessLongRunning",
        RawObservation::ProcessTimedOut { .. }    => "ProcessTimedOut",
        RawObservation::ProcessCancelled          => "ProcessCancelled",
        RawObservation::ProcessSpawnFailed { .. } => "ProcessSpawnFailed",
        RawObservation::CpuUsage { .. }           => "CpuUsage",
        RawObservation::MemoryPressure { .. }     => "MemoryPressure",
        RawObservation::BatteryStatus { .. }      => "BatteryStatus",
        RawObservation::NetworkUsage { .. }       => "NetworkUsage",
        RawObservation::UserIdleSeconds { .. }    => "UserIdle",
        RawObservation::UserResumed               => "UserResumed",
        RawObservation::ClockTick { .. }          => "ClockTick",
        RawObservation::ActiveWindowChanged { .. }=> "WindowChanged",
        RawObservation::FileSaved { .. }          => "FileSaved",
        RawObservation::UserMessage { .. }        => "UserMessage",
        RawObservation::AiMessage { .. }          => "AiMessage",
        RawObservation::IdeEvent { .. }           => "IdeEvent",
        RawObservation::ClipboardCopied { .. }    => "ClipboardCopied",
        RawObservation::BrowserNavigated { .. }   => "BrowserNavigated",
        RawObservation::NotificationReceived { .. } => "NotificationReceived",
        RawObservation::MemoryUpdate { .. }       => "MemoryUpdate",
        RawObservation::AccessibilityEvent { .. } => "AccessibilityEvent",
        RawObservation::TerminalOutput { .. }     => "TerminalOutput",
        RawObservation::StateTransition { .. }    => "StateTransition",
    }
}

pub fn obs_summary(obs: &RawObservation) -> String {
    match obs {
        RawObservation::ProcessStarted { command } => format!("cmd={}", command),
        RawObservation::ProcessExited { code }     => format!("code={:?}", code),
        RawObservation::CpuUsage { percent }       => format!("{:.1}%", percent),
        RawObservation::MemoryPressure { used_mb, total_mb } => format!("{}/{}MB", used_mb, total_mb),
        RawObservation::UserIdleSeconds { secs }   => format!("idle={}s", secs),
        RawObservation::ClockTick { hour }         => format!("hour={}", hour),
        RawObservation::ActiveWindowChanged { app_name, .. } => format!("app={}", app_name),
        RawObservation::FileSaved { path, .. }     => {
            let name = std::path::Path::new(path)
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap_or(path);
            format!("file={}", name)
        }
        RawObservation::UserMessage { text } => format!("\"{}\"", &text[..text.len().min(60)]),
        RawObservation::IdeEvent { payload } => format!("type={}", payload.r#type),
        RawObservation::BrowserNavigated { url, .. } => format!("url={}", url),
        RawObservation::NotificationReceived { app, .. } => format!("app={}", app),
        _ => String::new(),
    }
}
