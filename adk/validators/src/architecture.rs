// Architecture Rule Validator
// Checks: module structure, dependency direction, ADK isolation, subsystem independence.

use crate::ValidationResult;
use regex::Regex;
use std::path::Path;
use walkdir::WalkDir;

pub fn validate(src: &Path) -> Vec<ValidationResult> {
    let mut results = Vec::new();

    // ── Rule 1: adk module must not be imported by non-adk production modules ──
    results.push(check_adk_isolation(src));

    // ── Rule 2: Required modules must exist ──────────────────────────────────
    let required_modules = [
        ("brain/coordinator.rs",    "BrainCoordinator"),
        ("decision/scorer.rs",      "DecisionEngine scorer"),
        ("context/aggregator.rs",   "ContextAggregator"),
        ("voice/manager.rs",        "VoiceManager"),
        ("observation/ide_server.rs","IdeServer"),
        ("animation/registry.rs",   "AnimationRegistry"),
        ("memory/mod.rs",           "MemoryBank"),
        ("needs/mod.rs",            "NeedsEngine"),
        ("emotion/state.rs",        "EmotionalState"),
        ("personality/mod.rs",      "PersonalityProfile"),
        ("llm/mod.rs",              "LlmOrchestrator"),
        ("speech/mod.rs",           "SpeechEngine"),
        ("telemetry.rs",            "Telemetry DevBus"),
    ];

    for (path, label) in &required_modules {
        let full = src.join(path);
        if full.exists() {
            results.push(ValidationResult::pass(format!("Module exists: {}", label)));
        } else {
            results.push(ValidationResult::fail(
                format!("Missing required module: {}", label),
                format!("Expected at: src-tauri/src/{}", path),
            ));
        }
    }

    // ── Rule 3: Decision Engine must NOT import from Brain ───────────────────
    results.push(check_no_reverse_dep(src, "decision/", "crate::brain", "Decision → Brain (forbidden circular dep)"));

    // ── Rule 4: Animation must NOT import from LLM ──────────────────────────
    results.push(check_no_reverse_dep(src, "animation/", "crate::llm", "Animation → LLM (forbidden dep)"));

    // ── Rule 5: Voice must NOT import from Brain ─────────────────────────────
    results.push(check_no_reverse_dep(src, "voice/", "crate::brain", "Voice → Brain (forbidden dep)"));

    // ── Rule 6: Telemetry module must only use serde/net (no business logic) ──
    results.push(check_telemetry_purity(src));

    // ── Rule 7: main.rs must register the telemetry module ─────────────────────────
    let main_path = src.join("main.rs");
    if let Ok(content) = std::fs::read_to_string(&main_path) {
        if content.contains("mod telemetry") {
            results.push(ValidationResult::pass("main.rs declares `mod telemetry` (instrumentation registered)"));
        } else {
            results.push(ValidationResult::fail(
                "main.rs does not declare `mod telemetry`",
                "Telemetry instrumentation is not wired into production",
            ));
        }

        if content.contains("telemetry::start") {
            results.push(ValidationResult::pass("Telemetry UDP emitter is started in main()"));
        } else {
            results.push(ValidationResult::fail(
                "Telemetry UDP emitter not started in main.rs",
                "Add `telemetry::start(dev_bus.clone())` before tauri::Builder",
            ));
        }
    }

    results
}

fn check_adk_isolation(src: &Path) -> ValidationResult {
    let adk_use_re = Regex::new(r"use crate::adk").unwrap();
    let mut violators = Vec::new();

    for entry in WalkDir::new(src).into_iter().filter_map(|e| e.ok()) {
        let path = entry.path();
        if !path.extension().map(|e| e == "rs").unwrap_or(false) { continue; }

        if let Ok(content) = std::fs::read_to_string(path) {
            if adk_use_re.is_match(&content) {
                let rel = path.strip_prefix(src).unwrap_or(path);
                violators.push(rel.to_string_lossy().to_string());
            }
        }
    }

    if violators.is_empty() {
        ValidationResult::pass("ADK isolation: production modules do not import from ADK")
    } else {
        ValidationResult::fail(
            "ADK isolation VIOLATED: production modules import from ADK",
            format!("Violators: {}", violators.join(", ")),
        )
    }
}

fn check_no_reverse_dep(src: &Path, module_prefix: &str, forbidden_import: &str, msg: &str) -> ValidationResult {
    for entry in WalkDir::new(src.join(module_prefix.trim_end_matches('/'))).into_iter().filter_map(|e| e.ok()) {
        let path = entry.path();
        if !path.extension().map(|e| e == "rs").unwrap_or(false) { continue; }
        if let Ok(content) = std::fs::read_to_string(path) {
            if content.contains(forbidden_import) {
                let rel = path.strip_prefix(src).unwrap_or(path);
                return ValidationResult::fail(
                    msg,
                    format!("Found in: {}", rel.display()),
                );
            }
        }
    }
    ValidationResult::pass(format!("No forbidden dependency: {}", msg))
}

fn check_telemetry_purity(src: &Path) -> ValidationResult {
    let telemetry_path = src.join("telemetry.rs");
    if !telemetry_path.exists() {
        return ValidationResult::fail("Telemetry instrumentation module missing", "Expected src-tauri/src/telemetry.rs");
    }

    let forbidden_imports = ["crate::brain", "crate::decision", "crate::context", "crate::animation"];

    if let Ok(content) = std::fs::read_to_string(&telemetry_path) {
        for fi in &forbidden_imports {
            if content.contains(fi) {
                return ValidationResult::fail(
                    "Telemetry module imports business logic",
                    format!("File telemetry.rs imports '{}'", fi),
                );
            }
        }
    }

    ValidationResult::pass("Telemetry module only uses standard types — no business logic imports")
}
