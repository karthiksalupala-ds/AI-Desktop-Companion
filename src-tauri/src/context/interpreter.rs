use crate::observation::raw::RawObservation;
use super::signal::ContextSignal;
use std::time::Instant;

/// Converts raw observations into human-readable context signals.
/// NEVER makes decisions. Only interprets facts.
pub struct ContextInterpreter {
    build_fail_streak:   u32,
    last_process_output: Option<Instant>,
}

impl ContextInterpreter {
    pub fn new() -> Self {
        Self {
            build_fail_streak:   0,
            last_process_output: None,
        }
    }

    /// Returns zero or more context signals for a given raw observation.
    pub fn interpret(&mut self, obs: &RawObservation) -> Vec<(ContextSignal, f32)> {
        let mut out = Vec::new();

        match obs {
            RawObservation::ProcessStarted { .. } => {
                out.push((ContextSignal::BuildInProgress, 0.90));
            }

            RawObservation::ProcessOutput { line, .. } => {
                self.last_process_output = Some(Instant::now());
                let lower = line.to_lowercase();

                // Error detection
                if contains_any(&lower, &["error", "failed", "exception", "panic", "undefined", "cannot find"]) {
                    self.build_fail_streak += 1;
                    out.push((ContextSignal::BuildFailed { count: self.build_fail_streak }, 0.80));
                    if self.build_fail_streak >= 3 {
                        out.push((ContextSignal::UserFrustrated { confidence: 0.65 }, 0.65));
                    }
                }

                // Success detection
                if contains_any(&lower, &["finished", "completed", "done", "success", "passed", "compiled"]) {
                    self.build_fail_streak = 0;
                    out.push((ContextSignal::BuildSucceeded, 0.85));
                }

                // Compilation running
                if contains_any(&lower, &["compiling", "building", "running", "checking"]) {
                    out.push((ContextSignal::BuildInProgress, 0.70));
                }
            }

            RawObservation::ProcessExited { code: Some(0) } => {
                self.build_fail_streak = 0;
                out.push((ContextSignal::BuildSucceeded, 0.95));
            }

            RawObservation::ProcessExited { .. } => {
                self.build_fail_streak += 1;
                out.push((ContextSignal::BuildFailed { count: self.build_fail_streak }, 0.90));
            }

            RawObservation::ProcessSilent { silent_secs } => {
                if *silent_secs > 60 {
                    out.push((ContextSignal::ProcessStuck, 0.75));
                }
            }

            RawObservation::ProcessLongRunning { .. } => {
                out.push((ContextSignal::BuildInProgress, 0.60));
            }

            RawObservation::UserIdleSeconds { secs } => {
                if *secs > 1800 {
                    out.push((ContextSignal::UserIsAway { duration_secs: *secs }, 0.90));
                } else if *secs > 300 {
                    out.push((ContextSignal::UserIsAway { duration_secs: *secs }, 0.60));
                }
            }

            RawObservation::UserResumed => {
                out.push((ContextSignal::UserActive, 0.90));
                out.push((ContextSignal::NewActivity, 0.80));
            }

            RawObservation::CpuUsage { percent } => {
                if *percent > 85.0 {
                    out.push((ContextSignal::SystemUnderLoad { cpu_percent: *percent }, 0.70));
                } else if *percent > 50.0 {
                    out.push((ContextSignal::UserIsFocused { confidence: 0.55 }, 0.55));
                }
            }

            RawObservation::ClockTick { hour } => {
                if *hour >= 22 || *hour < 4 {
                    out.push((ContextSignal::LateNight, 0.90));
                } else if *hour >= 4 && *hour < 7 {
                    out.push((ContextSignal::EarlyMorning, 0.90));
                }
            }

            RawObservation::ActiveWindowChanged { title, app_name } => {
                let lower = title.to_lowercase();
                let app_lower = app_name.to_lowercase();
                if lower.contains("visual studio") || lower.contains("vscode") || lower.contains("intellij") || lower.contains("rustrover") || lower.contains("cursor") || lower.contains("ide") {
                    out.push((ContextSignal::Coding, 0.95));
                } else if lower.contains("powershell") || lower.contains("bash") || lower.contains("terminal") || lower.contains("cmd") || lower.contains("command prompt") {
                    out.push((ContextSignal::UsingTerminal, 0.95));
                } else if lower.contains("chrome") || lower.contains("firefox") || lower.contains("edge") || lower.contains("safari") || lower.contains("brave") {
                    out.push((ContextSignal::BrowsingWeb, 0.85));
                }
            }

            RawObservation::FileSaved { path, snippet } => {
                let file_name = std::path::Path::new(path)
                    .file_name()
                    .unwrap_or_default()
                    .to_string_lossy()
                    .to_string();
                out.push((ContextSignal::WritingCode { file: file_name, snippet: snippet.clone() }, 0.95));
                out.push((ContextSignal::Coding, 0.70));
            }

            RawObservation::UserMessage { text } => {
                out.push((ContextSignal::UserChat { text: text.clone() }, 1.0));
                out.push((ContextSignal::UserActive, 1.0));
            }

            _ => {}
        }

        out
    }
}

/// Check if a line contains any of the given keyword tokens
fn contains_any(line: &str, keywords: &[&str]) -> bool {
    keywords.iter().any(|&kw| line.contains(kw))
}
