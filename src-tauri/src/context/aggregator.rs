use serde::{Deserialize, Serialize};
use crate::observation::raw::RawObservation;
use super::interpreter::ContextInterpreter;
use super::signal::ContextSignal;
use super::snapshot::ContextSnapshot;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorldState {
    pub active_app: String,
    pub active_window_title: String,
    pub idle_secs: u64,
    pub cpu_percent: f32,
    pub used_memory_mb: u64,
    pub network_bytes_in: u64,
    pub network_bytes_out: u64,
    pub last_file_saved: String,
    
    // Abstracted context
    pub is_coding: bool,
    pub is_browsing: bool,
    pub is_terminal: bool,

    // Active Context Signals (for the Brain's decision engine)
    pub active_signals: Vec<ContextSignal>,

    // IDE integration
    pub active_ide_file: Option<String>,
    pub active_ide_cursor_line: Option<u32>,
    pub active_ide_diagnostics_error_count: u32,
    pub active_ide_diagnostics_warning_count: u32,
    pub active_terminal_command: Option<String>,
    pub last_build_exit_code: Option<i32>,
    pub last_build_duration_ms: Option<u64>,
    pub last_diagnostic: Option<String>,
}

impl WorldState {
    pub fn new() -> Self {
        Self {
            active_app: String::new(),
            active_window_title: String::new(),
            idle_secs: 0,
            cpu_percent: 0.0,
            used_memory_mb: 0,
            network_bytes_in: 0,
            network_bytes_out: 0,
            last_file_saved: String::new(),
            is_coding: false,
            is_browsing: false,
            is_terminal: false,
            active_signals: Vec::new(),
            active_ide_file: None,
            active_ide_cursor_line: None,
            active_ide_diagnostics_error_count: 0,
            active_ide_diagnostics_warning_count: 0,
            active_terminal_command: None,
            last_build_exit_code: None,
            last_build_duration_ms: None,
            last_diagnostic: None,
        }
    }
}

pub struct ContextAggregator {
    pub world_state: WorldState,
    interpreter: ContextInterpreter,
    snapshot: ContextSnapshot,
}

impl ContextAggregator {
    pub fn new() -> Self {
        Self {
            world_state: WorldState::new(),
            interpreter: ContextInterpreter::new(),
            snapshot: ContextSnapshot::new(),
        }
    }

    /// Merges an incoming observation into the WorldState.
    /// Returns significant signals that should wake the Brain.
    pub fn ingest(&mut self, obs: &RawObservation) -> Vec<ContextSignal> {
        let pairs = self.interpreter.interpret(obs);
        let mut significant = Vec::new();

        for (signal, confidence) in pairs {
            if confidence >= 0.60 {
                significant.push(signal.clone());
            }
            self.snapshot.add_signal(signal, confidence);
        }

        // Update the world state snapshot of active signals
        self.world_state.active_signals = self.snapshot.active_signals();

        match obs {
            RawObservation::ActiveWindowChanged { title, app_name } => {
                if self.world_state.active_app != *app_name || self.world_state.active_window_title != *title {
                    self.world_state.active_app = app_name.clone();
                    self.world_state.active_window_title = title.clone();
                    
                    let lower = app_name.to_lowercase();
                    let title_lower = title.to_lowercase();

                    self.world_state.is_coding = lower.contains("code") || lower.contains("devenv") || lower.contains("rustrover") || lower.contains("idea") || title_lower.contains("visual studio");
                    self.world_state.is_terminal = lower.contains("terminal") || lower.contains("powershell") || lower.contains("cmd");
                    self.world_state.is_browsing = lower.contains("chrome") || lower.contains("edge") || lower.contains("firefox");
                }
            }
            RawObservation::UserIdleSeconds { secs } => {
                self.world_state.idle_secs = *secs;
            }
            RawObservation::UserResumed => {
                self.world_state.idle_secs = 0;
            }
            RawObservation::CpuUsage { percent } => {
                self.world_state.cpu_percent = *percent;
            }
            RawObservation::MemoryPressure { used_mb, .. } => {
                self.world_state.used_memory_mb = *used_mb;
            }
            RawObservation::NetworkUsage { bytes_in, bytes_out } => {
                self.world_state.network_bytes_in = *bytes_in;
                self.world_state.network_bytes_out = *bytes_out;
            }
            RawObservation::FileSaved { path, .. } => {
                let file_name = std::path::Path::new(path)
                    .file_name()
                    .unwrap_or_default()
                    .to_string_lossy()
                    .to_string();
                self.world_state.last_file_saved = file_name;
            }
            RawObservation::IdeEvent { payload } => {
                match payload.r#type.as_str() {
                    "active_file" => {
                        self.world_state.active_ide_file = payload.file.clone();
                    }
                    "cursor" => {
                        self.world_state.active_ide_cursor_line = payload.line;
                    }
                    "diagnostic" => {
                        if let Some(sev) = &payload.severity {
                            if sev == "error" {
                                self.world_state.active_ide_diagnostics_error_count += 1;
                            } else if sev == "warning" {
                                self.world_state.active_ide_diagnostics_warning_count += 1;
                            }
                        }
                    }
                    "terminal" => {
                        self.world_state.active_terminal_command = payload.command.clone();
                    }
                    "terminal_session" => {
                        if let Some(cmd) = &payload.command {
                            self.world_state.active_terminal_command = Some(cmd.clone());
                        }
                        self.world_state.last_build_exit_code = payload.exit_code;
                        
                        // We also need to emit new signals based on this.
                        // The IdeServer or Aggregator should deserialize the terminal_session payload's stdout.
                        // Since Aggregator only updates WorldState and returns `significant` signals,
                        // we'll parse the `stdout` JSON here and push context signals.
                        if let Some(stdout) = &payload.stdout {
                            if let Ok(session) = serde_json::from_str::<serde_json::Value>(stdout) {
                                let status = session["status"].as_str().unwrap_or("running");
                                let evt = session["last_event"].as_str();

                                if status == "success" && evt == Some("Build Succeeded") {
                                    significant.push(ContextSignal::BuildSucceeded);
                                } else if status == "failed" {
                                    significant.push(ContextSignal::BuildFailed { count: 1 });
                                } else if status == "running" && evt == Some("Build Started") {
                                    significant.push(ContextSignal::BuildInProgress);
                                }

                                if let Some(errs) = session["errors"].as_u64() {
                                    self.world_state.active_ide_diagnostics_error_count = errs as u32;
                                }
                                if let Some(warns) = session["warnings"].as_u64() {
                                    self.world_state.active_ide_diagnostics_warning_count = warns as u32;
                                }
                                if let Some(dur) = session["duration_ms"].as_u64() {
                                    self.world_state.last_build_duration_ms = Some(dur);
                                }

                                if let Some(diagnostics) = session["diagnostics"].as_array() {
                                    if !diagnostics.is_empty() {
                                        let d = &diagnostics[0];
                                        if let (Some(f), Some(l), Some(m)) = (d["file"].as_str(), d["line"].as_u64(), d["message"].as_str()) {
                                            self.world_state.last_diagnostic = Some(format!("File: {}\nLine: {}\nError: {}", f, l, m));
                                        }
                                    }
                                }
                            }
                        }
                    }
                    "build" => {
                        self.world_state.last_build_exit_code = payload.exit_code;
                    }
                    _ => {}
                }
            }
            _ => {}
        }

        significant
    }
}
