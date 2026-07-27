use crate::process_wrapper::{RawProcessEvent, StreamKind};
use serde::Serialize;
use std::{
    collections::HashMap,
    time::{Duration, Instant},
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize)]
pub enum CompanionEventKind {
    TaskStarted,
    TaskCompleted,
    ErrorOccurred,
    ConfirmationRequired,
    LongRunning,
    ProcessStuck,
}

#[derive(Debug, Clone, Serialize)]
pub struct CompanionEvent {
    pub kind: CompanionEventKind,
    pub confidence: f32,
    pub spoken_text: String,
    pub source: String,
}

pub struct EventDetector {
    last_emitted: HashMap<CompanionEventKind, Instant>,
    debounce: Duration,
}

struct DetectionRule {
    kind: CompanionEventKind,
    confidence: f32,
    source: &'static str,
    spoken_text: &'static str,
    patterns: &'static [&'static str],
}

const CONFIRMATION_RULE: DetectionRule = DetectionRule {
    kind: CompanionEventKind::ConfirmationRequired,
    confidence: 0.88,
    source: "confirmation-pattern",
    spoken_text: "Codex is asking for your confirmation before it can continue.",
    patterns: &[
        r"\b(confirm|confirmation|approval|approve)\b",
        "requires permission",
        "allow this action",
        "do you want to",
        "proceed?",
        "[y/n]",
    ],
};

const COMPLETION_RULE: DetectionRule = DetectionRule {
    kind: CompanionEventKind::TaskCompleted,
    confidence: 0.82,
    source: "completion-pattern",
    spoken_text: "The output says the task is complete.",
    patterns: &[
        r"\b(completed|complete|done|finished|success|succeeded)\b",
        "all tests passed",
        "build finished",
        "finished successfully",
    ],
};

const ERROR_RULE: DetectionRule = DetectionRule {
    kind: CompanionEventKind::ErrorOccurred,
    confidence: 0.82,
    source: "error-pattern",
    spoken_text: "I saw a problem in the output.",
    patterns: &[
        r"\b(error|failed|failure|exception|panic|fatal)\b",
        "permission denied",
        "access is denied",
        "not found",
        "timed out",
        "could not",
        "cannot find",
    ],
};

impl EventDetector {
    pub fn new() -> Self {
        Self {
            last_emitted: HashMap::new(),
            debounce: Duration::from_millis(500),
        }
    }

    pub fn detect(&mut self, raw: &RawProcessEvent) -> Option<CompanionEvent> {
        let event = match raw {
            RawProcessEvent::Started { .. } => Some(CompanionEvent {
                kind: CompanionEventKind::TaskStarted,
                confidence: 0.95,
                spoken_text: "I'm keeping an eye on this for you.".to_string(),
                source: "process-start".to_string(),
            }),
            RawProcessEvent::Output { stream, line } => self.detect_from_output(stream, line),
            RawProcessEvent::Exit { code: Some(0) } => Some(CompanionEvent {
                kind: CompanionEventKind::TaskCompleted,
                confidence: 0.95,
                spoken_text: "All finished! Everything looks great.".to_string(),
                source: "exit-code".to_string(),
            }),
            RawProcessEvent::Exit { code } => Some(CompanionEvent {
                kind: CompanionEventKind::ErrorOccurred,
                confidence: 0.95,
                spoken_text: match code {
                    Some(_) => "Hmm, looks like there was a hiccup here.".to_string(),
                    None => "The process ended unexpectedly.".to_string(),
                },
                source: "exit-code".to_string(),
            }),
            RawProcessEvent::LongRunning { elapsed_secs: _ } => Some(CompanionEvent {
                kind: CompanionEventKind::LongRunning,
                confidence: 0.7,
                spoken_text: "Still working away... I'll keep watching.".to_string(),
                source: "elapsed-time".to_string(),
            }),
            RawProcessEvent::TimedOut { elapsed_secs: _ } => Some(CompanionEvent {
                kind: CompanionEventKind::ProcessStuck,
                confidence: 0.9,
                spoken_text: "This is taking a bit long. Might need your attention.".to_string(),
                source: "timeout".to_string(),
            }),
            RawProcessEvent::Silent { silent_secs: _ } => Some(CompanionEvent {
                kind: CompanionEventKind::ProcessStuck,
                confidence: 0.75,
                spoken_text: "It's quieted down. The process might be stuck.".to_string(),
                source: "no-output".to_string(),
            }),
            RawProcessEvent::Cancelled => Some(CompanionEvent {
                kind: CompanionEventKind::ErrorOccurred,
                confidence: 0.9,
                spoken_text: "Got it, process stopped.".to_string(),
                source: "cancel".to_string(),
            }),
            RawProcessEvent::SpawnFailed { .. } => Some(CompanionEvent {
                kind: CompanionEventKind::ErrorOccurred,
                confidence: 1.0,
                spoken_text: "Couldn't launch that process.".to_string(),
                source: "spawn".to_string(),
            }),
        }?;

        self.debounce_event(event)
    }

    fn detect_from_output(&self, stream: &StreamKind, line: &str) -> Option<CompanionEvent> {
        let normalized = line.trim().to_lowercase();

        if normalized.is_empty() {
            return None;
        }

        if matches!(stream, StreamKind::Stderr) && rule_matches(&ERROR_RULE, &normalized) {
            return Some(CompanionEvent {
                kind: CompanionEventKind::ErrorOccurred,
                confidence: 0.87,
                spoken_text: summarize_error(line),
                source: "stderr".to_string(),
            });
        }

        if let Some(event) = event_from_rule(&CONFIRMATION_RULE, &normalized) {
            return Some(event);
        }

        if let Some(event) = event_from_rule(&COMPLETION_RULE, &normalized) {
            return Some(event);
        }

        if rule_matches(&ERROR_RULE, &normalized) {
            return Some(CompanionEvent {
                kind: CompanionEventKind::ErrorOccurred,
                confidence: ERROR_RULE.confidence,
                spoken_text: summarize_error(line),
                source: ERROR_RULE.source.to_string(),
            });
        }

        None
    }

    fn debounce_event(&mut self, event: CompanionEvent) -> Option<CompanionEvent> {
        if event.confidence < 0.6 {
            return None;
        }

        let now = Instant::now();
        let debounce = debounce_for(event.kind).max(self.debounce);
        let can_emit = self
            .last_emitted
            .get(&event.kind)
            .map(|last| now.duration_since(*last) >= debounce)
            .unwrap_or(true);

        if can_emit {
            self.last_emitted.insert(event.kind, now);
            Some(event)
        } else {
            None
        }
    }
}

fn event_from_rule(rule: &DetectionRule, line: &str) -> Option<CompanionEvent> {
    rule_matches(rule, line).then(|| CompanionEvent {
        kind: rule.kind,
        confidence: rule.confidence,
        spoken_text: rule.spoken_text.to_string(),
        source: rule.source.to_string(),
    })
}

fn rule_matches(rule: &DetectionRule, line: &str) -> bool {
    rule.patterns
        .iter()
        .any(|pattern| regex_like_match(pattern, line))
}

fn regex_like_match(pattern: &str, line: &str) -> bool {
    if let Some(alternatives) = pattern
        .strip_prefix(r"\b(")
        .and_then(|pattern| pattern.strip_suffix(r")\b"))
    {
        return alternatives
            .split('|')
            .any(|word| contains_word(line, word));
    }

    if let Some(word) = pattern
        .strip_prefix(r"\b")
        .and_then(|pattern| pattern.strip_suffix(r"\b"))
    {
        return contains_word(line, word);
    }

    line.contains(pattern)
}

fn contains_word(line: &str, word: &str) -> bool {
    line.split(|character: char| !character.is_ascii_alphanumeric() && character != '_')
        .any(|part| part == word)
}

fn debounce_for(kind: CompanionEventKind) -> Duration {
    match kind {
        CompanionEventKind::TaskStarted => Duration::from_millis(500),
        CompanionEventKind::TaskCompleted => Duration::from_secs(2),
        CompanionEventKind::ErrorOccurred => Duration::from_secs(8),
        CompanionEventKind::ConfirmationRequired => Duration::from_secs(15),
        CompanionEventKind::LongRunning => Duration::from_secs(60),
        CompanionEventKind::ProcessStuck => Duration::from_secs(60),
    }
}

fn summarize_error(line: &str) -> String {
    let clean = line.trim().to_lowercase();

    if clean.contains("permission denied") || clean.contains("access is denied") {
        "The process needs permission it does not have.".to_string()
    } else if clean.contains("not found") || clean.contains("cannot find") {
        "A file or command could not be found.".to_string()
    } else if clean.contains("timed out") || clean.contains("timeout") {
        "The process took too long to respond.".to_string()
    } else if clean.contains("test") && (clean.contains("failed") || clean.contains("failure")) {
        "One or more tests failed.".to_string()
    } else if clean.contains("compile") || clean.contains("compiler") {
        "The code did not compile successfully.".to_string()
    } else if clean.contains("panic") {
        "The program stopped unexpectedly.".to_string()
    } else {
        "Something went wrong while the process was running.".to_string()
    }
}

fn format_duration(seconds: u64) -> String {
    if seconds < 60 {
        format!("{seconds} seconds")
    } else {
        let minutes = seconds / 60;
        let remaining = seconds % 60;

        if remaining == 0 {
            format!("{minutes} minutes")
        } else {
            format!("{minutes} minutes and {remaining} seconds")
        }
    }
}
