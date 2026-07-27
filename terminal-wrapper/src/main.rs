mod provider;
mod parser;
mod streamer;

use provider::{TerminalProvider, DefaultTerminalProvider, TerminalEvent};
use parser::{TerminalParser, ParsedEvent};
use streamer::{Streamer, TerminalSession};
use tokio::sync::mpsc;
use std::env;

#[tokio::main]
async fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() < 2 {
        eprintln!("Usage: pet <command> [args...]");
        std::process::exit(1);
    }

    let command = &args[1];
    let cmd_args = &args[2..];

    let full_command = format!("{} {}", command, cmd_args.join(" "));

    let mut streamer = Streamer::connect().await.unwrap_or_else(|e| {
        eprintln!("Warning: Pet desktop app is not running. ({})", e);
        // We could exit, but maybe the user just wants to run the command anyway
        std::process::exit(1);
    });

    let mut session = TerminalSession::new(&full_command);
    
    // Initial transmission
    let _ = streamer.send_session(&session).await;

    let (tx, mut rx) = mpsc::channel(100);
    let mut provider = DefaultTerminalProvider::new();

    if let Err(e) = provider.spawn(command, cmd_args, tx).await {
        eprintln!("Error: {}", e);
        session.status = "failed".to_string();
        let _ = streamer.send_session(&session).await;
        std::process::exit(1);
    }

    let mut parser = TerminalParser::new(command);
    let start_time = std::time::Instant::now();
    let mut last_update = std::time::Instant::now();

    while let Some(event) = rx.recv().await {
        match event {
            TerminalEvent::StdoutLine(line) | TerminalEvent::StderrLine(line) => {
                if let Some(parsed) = parser.parse_line(&line) {
                    // Update session
                    match parsed {
                        ParsedEvent::BuildStarted => session.last_event = Some("Build Started".to_string()),
                        ParsedEvent::BuildSucceeded => session.last_event = Some("Build Succeeded".to_string()),
                        ParsedEvent::BuildFailed => session.last_event = Some("Build Failed".to_string()),
                        ParsedEvent::TestsStarted => session.last_event = Some("Tests Started".to_string()),
                        ParsedEvent::TestsPassed => session.last_event = Some("Tests Passed".to_string()),
                        ParsedEvent::TestsFailed => session.last_event = Some("Tests Failed".to_string()),
                        ParsedEvent::Panic => session.last_event = Some("Panic".to_string()),
                        ParsedEvent::GitMergeConflict => session.last_event = Some("Merge Conflict".to_string()),
                        ParsedEvent::GitPullSuccess => session.last_event = Some("Pull Success".to_string()),
                        ParsedEvent::Diagnostic(diag) => {
                            session.diagnostics.push(diag);
                        }
                    }

                    // Send periodic updates or immediately on high priority events
                    session.duration_ms = start_time.elapsed().as_millis() as u64;
                    session.errors = parser.errors;
                    session.warnings = parser.warnings;
                    let _ = streamer.send_session(&session).await;
                    last_update = std::time::Instant::now();
                } else if last_update.elapsed().as_secs() > 1 {
                    // Send heartbeat so brain knows command is still running
                    session.duration_ms = start_time.elapsed().as_millis() as u64;
                    session.errors = parser.errors;
                    session.warnings = parser.warnings;
                    let _ = streamer.send_session(&session).await;
                    last_update = std::time::Instant::now();
                }
            }
            TerminalEvent::Finished { .. } => {}
            _ => {}
        }
    }

    let exit_code = provider.wait().await.unwrap_or(1);
    
    session.ended_at = Some(chrono::Utc::now().to_rfc3339());
    session.duration_ms = start_time.elapsed().as_millis() as u64;
    session.status = if exit_code == 0 { "success".to_string() } else { "failed".to_string() };
    session.errors = parser.errors;
    session.warnings = parser.warnings;
    
    let _ = streamer.send_session(&session).await;

    std::process::exit(exit_code);
}
