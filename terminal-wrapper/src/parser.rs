use regex::Regex;
use crate::provider::CompilerDiagnostic;

#[derive(Debug, Clone)]
pub enum ParsedEvent {
    BuildStarted,
    BuildSucceeded,
    BuildFailed,
    Diagnostic(CompilerDiagnostic),
    TestsStarted,
    TestsPassed,
    TestsFailed,
    Panic,
    GitMergeConflict,
    GitPullSuccess,
}

pub struct TerminalParser {
    pub is_cargo: bool,
    pub is_npm: bool,
    cargo_regex: Regex,
    npm_regex: Regex,
    pub warnings: u32,
    pub errors: u32,
}

impl TerminalParser {
    pub fn new(command: &str) -> Self {
        Self {
            is_cargo: command == "cargo",
            is_npm: command == "npm" || command == "pnpm" || command == "yarn",
            // regex to match rustc json: {"message":{"level":"error","message":"..."}}
            // But we didn't inject --message-format=json so we will regex plain text!
            // Example rust error: "error[E0596]: cannot borrow `*world` as mutable"
            // Next line: "  --> src\decision\scorer.rs:20:5"
            cargo_regex: Regex::new(r"error\[E\d+\]:\s*(.+)").unwrap(),
            // Generic fallback for file:line:col
            npm_regex: Regex::new(r"(.+?):(\d+):(\d+)\s+-\s+(error|warning)\s*(.+)").unwrap(),
            warnings: 0,
            errors: 0,
        }
    }

    pub fn parse_line(&mut self, line: &str) -> Option<ParsedEvent> {
        let lower = line.to_lowercase();
        
        if self.is_cargo {
            if lower.contains("compiling ") {
                return Some(ParsedEvent::BuildStarted);
            }
            if lower.contains("running tests") {
                return Some(ParsedEvent::TestsStarted);
            }
            if lower.contains("test result: ok") {
                return Some(ParsedEvent::TestsPassed);
            }
            if lower.contains("test result: FAILED") {
                return Some(ParsedEvent::TestsFailed);
            }
            if lower.contains("thread 'main' panicked") {
                return Some(ParsedEvent::Panic);
            }
            if lower.contains("finished `dev` profile") || lower.contains("finished release [optimized]") {
                return Some(ParsedEvent::BuildSucceeded);
            }
            if lower.contains("could not compile") {
                return Some(ParsedEvent::BuildFailed);
            }

            if let Some(caps) = self.cargo_regex.captures(line) {
                self.errors += 1;
                // Since this is stateless single-line regex, extracting file/line requires state machine.
                // We'll emit a simple diagnostic here for the MVP.
                let msg = caps.get(1).unwrap().as_str().to_string();
                return Some(ParsedEvent::Diagnostic(CompilerDiagnostic {
                    file: "unknown".to_string(), // In full implementation, we'd buffer lines to find `--> file:line`
                    line: 0,
                    column: 0,
                    message: msg,
                    severity: "error".to_string(),
                }));
            }
        }
        
        if self.is_npm {
            if let Some(caps) = self.npm_regex.captures(line) {
                let file = caps.get(1).unwrap().as_str().to_string();
                let l = caps.get(2).unwrap().as_str().parse().unwrap_or(0);
                let c = caps.get(3).unwrap().as_str().parse().unwrap_or(0);
                let sev = caps.get(4).unwrap().as_str().to_string();
                let msg = caps.get(5).unwrap().as_str().to_string();

                if sev == "error" { self.errors += 1; } else { self.warnings += 1; }

                return Some(ParsedEvent::Diagnostic(CompilerDiagnostic {
                    file,
                    line: l,
                    column: c,
                    message: msg,
                    severity: sev,
                }));
            }
        }

        // Generic checks
        if lower.contains("automatic merge failed; fix conflicts") {
            return Some(ParsedEvent::GitMergeConflict);
        }
        if lower.contains("fast-forward") || lower.contains("up to date") {
            return Some(ParsedEvent::GitPullSuccess);
        }

        None
    }
}
