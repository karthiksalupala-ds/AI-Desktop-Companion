use crate::observation::raw::RawObservation;
use super::signal::ContextSignal;
use std::time::Instant;

/// Converts raw observations into human-readable context signals.
/// NEVER makes decisions. Only interprets facts.
pub struct ContextInterpreter {
    build_fail_streak:   u32,
    current_build_id:    u64,
    last_process_output: Option<Instant>,
}

impl ContextInterpreter {
    pub fn new() -> Self {
        Self {
            build_fail_streak:   0,
            current_build_id:    0,
            last_process_output: None,
        }
    }

    /// Returns zero or more context signals for a given raw observation.
    pub fn interpret(&mut self, obs: &RawObservation) -> Vec<(ContextSignal, f32)> {
        let mut out = Vec::new();

        match obs {
            RawObservation::ProcessStarted { .. } => {
                self.current_build_id += 1;
                out.push((ContextSignal::BuildInProgress { id: self.current_build_id }, 0.90));
            }

            RawObservation::ProcessOutput { line, .. } => {
                self.last_process_output = Some(Instant::now());
                let lower = line.to_lowercase();

                // Error detection
                if contains_any(&lower, &["error", "failed", "exception", "panic", "undefined", "cannot find"]) {
                    self.build_fail_streak += 1;
                    out.push((ContextSignal::BuildFailed { id: self.current_build_id, count: self.build_fail_streak }, 0.80));
                    if self.build_fail_streak >= 3 {
                        out.push((ContextSignal::UserFrustrated { confidence: 0.65 }, 0.65));
                    }
                }

                // Success detection
                if contains_any(&lower, &["finished", "completed", "done", "success", "passed", "compiled"]) {
                    self.build_fail_streak = 0;
                    out.push((ContextSignal::BuildSucceeded { id: self.current_build_id }, 0.85));
                }

                // Compilation running
                if contains_any(&lower, &["compiling", "building", "running", "checking"]) {
                    out.push((ContextSignal::BuildInProgress { id: self.current_build_id }, 0.70));
                }
            }

            RawObservation::ProcessExited { code: Some(0) } => {
                self.build_fail_streak = 0;
                out.push((ContextSignal::BuildSucceeded { id: self.current_build_id }, 0.95));
            }

            RawObservation::ProcessExited { .. } => {
                self.build_fail_streak += 1;
                out.push((ContextSignal::BuildFailed { id: self.current_build_id, count: self.build_fail_streak }, 0.95));
            }

            RawObservation::ProcessSilent { silent_secs } => {
                if *silent_secs > 60 {
                    out.push((ContextSignal::ProcessStuck, 0.75));
                }
            }

            RawObservation::ProcessLongRunning { .. } => {
                out.push((ContextSignal::BuildInProgress { id: self.current_build_id }, 0.60));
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

            RawObservation::ActiveWindowChanged { title, app_name, .. } => {
                let lower = title.to_lowercase();
                let app_lower = app_name.to_lowercase();
                
                // 1. Check strict app name matches first
                if app_lower.contains("msedge") || app_lower.contains("chrome") || app_lower.contains("firefox") || app_lower.contains("safari") || app_lower.contains("brave") {
                    out.push((ContextSignal::BrowsingWeb, 0.95));
                    println!("[CONTEXT-DEBUG] app={} → BrowsingWeb", app_name);
                } else if app_lower.contains("code") || app_lower.contains("idea") || app_lower.contains("ide") || app_lower.contains("rustrover") || app_lower.contains("cursor") {
                    out.push((ContextSignal::Coding { app_name: app_name.clone(), title: title.clone() }, 0.95));
                    println!("[CONTEXT-DEBUG] app={} → Coding", app_name);
                } else if app_lower.contains("powershell") || app_lower.contains("bash") || app_lower.contains("terminal") || app_lower.contains("cmd") || app_lower.contains("windows terminal") {
                    out.push((ContextSignal::UsingTerminal, 0.95));
                    println!("[CONTEXT-DEBUG] app={} → UsingTerminal", app_name);
                } 
                // 2. Fallback to title parsing
                else if lower.contains("visual studio") || lower.contains("vscode") || lower.contains("intellij") || lower.contains("rustrover") || lower.contains("cursor") || lower.contains("ide") {
                    out.push((ContextSignal::Coding { app_name: app_name.clone(), title: title.clone() }, 0.85));
                    println!("[CONTEXT-DEBUG] title={} → Coding", title);
                } else if lower.contains("powershell") || lower.contains("bash") || lower.contains("terminal") || lower.contains("cmd") || lower.contains("command prompt") {
                    out.push((ContextSignal::UsingTerminal, 0.85));
                    println!("[CONTEXT-DEBUG] title={} → UsingTerminal", title);
                } else if lower.contains("chrome") || lower.contains("firefox") || lower.contains("edge") || lower.contains("safari") || lower.contains("brave") {
                    out.push((ContextSignal::BrowsingWeb, 0.85));
                    println!("[CONTEXT-DEBUG] title={} → BrowsingWeb", title);
                }
            }

            RawObservation::FileSaved { path, snippet } => {
                let file_name = std::path::Path::new(path)
                    .file_name()
                    .unwrap_or_default()
                    .to_string_lossy()
                    .to_string();
                out.push((ContextSignal::WritingCode { file: file_name.clone(), snippet: snippet.clone() }, 0.95));
                out.push((ContextSignal::Coding { app_name: "Editor".to_string(), title: file_name }, 0.70));
            }

            RawObservation::UserMessage { text } => {
                out.push((ContextSignal::UserChat { text: text.clone() }, 1.0));
            }
            RawObservation::AiMessage { text } => {
                out.push((ContextSignal::AiChat { text: text.clone() }, 1.0));
            }
            RawObservation::MemoryUpdate { payload } => {
                if let Ok(update) = serde_json::from_str(&payload) {
                    out.push((ContextSignal::MemoryUpdate { payload: update }, 1.0));
                }
            }
            RawObservation::StateTransition { next_state } => {
                let state = match next_state.as_str() {
                    "Understanding" => crate::memory::session::JarvisState::Understanding,
                    "Engaged" => crate::memory::session::JarvisState::Engaged,
                    "WaitingForUser" => crate::memory::session::JarvisState::WaitingForUser,
                    "FollowingUp" => crate::memory::session::JarvisState::FollowingUp,
                    "Working" => crate::memory::session::JarvisState::Working,
                    _ => crate::memory::session::JarvisState::Observing,
                };
                out.push((ContextSignal::StateTransition { next_state: state }, 1.0));
            }

            RawObservation::IdeEvent { payload } => {
                match payload.r#type.as_str() {
                    "save" => {
                        if let Some(file) = &payload.file {
                            out.push((ContextSignal::WritingCode { 
                                file: file.clone(), 
                                snippet: payload.content.clone() 
                            }, 0.95));
                            out.push((ContextSignal::Coding { app_name: "IDE".to_string(), title: file.clone() }, 0.90));
                        }
                    }
                    "active_file" => {
                        let file_title = payload.file.clone().unwrap_or_else(|| "Unknown".to_string());
                        out.push((ContextSignal::Coding { app_name: "IDE".to_string(), title: file_title }, 0.80));
                    }
                    "build" | "terminal" => {
                        out.push((ContextSignal::UsingTerminal, 0.70));
                        if let Some(cmd) = &payload.command {
                            let lower = cmd.to_lowercase();
                            if lower.contains("git push") || lower.contains("git commit") {
                                // Treat git pushes/commits as completed tasks for celebration
                                out.push((ContextSignal::BuildSucceeded { id: 9999 }, 0.90));
                            } else if lower.contains("build") || lower.contains("dev") {
                                out.push((ContextSignal::BuildInProgress { id: 9998 }, 0.85));
                            }
                        }
                    }
                    "diagnostic" => {
                        if payload.severity.as_deref() == Some("error") {
                            out.push((ContextSignal::UserFrustrated { confidence: 0.40 }, 0.40)); 
                        }
                    }
                    _ => {}
                }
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
