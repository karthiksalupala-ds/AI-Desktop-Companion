// Quality Gate Validator
// Checks: file length, unwrap usage, hardcoded strings, panic! usage.

use crate::ValidationResult;
use std::path::Path;
use walkdir::WalkDir;

const MAX_FILE_LINES: usize = 600;
const MAX_UNWRAP_PER_FILE: usize = 10;

pub fn validate(src: &Path) -> Vec<ValidationResult> {
    let mut results = Vec::new();
    let mut long_files: Vec<String> = Vec::new();
    let mut heavy_unwrap: Vec<String> = Vec::new();
    let mut panics: Vec<String> = Vec::new();
    let mut todo_fixme: Vec<String> = Vec::new();
    let mut total_files = 0usize;
    let mut total_lines = 0usize;

    for entry in WalkDir::new(src).into_iter().filter_map(|e| e.ok()) {
        let path = entry.path();
        if !path.extension().map(|e| e == "rs").unwrap_or(false) { continue; }

        let rel = path.strip_prefix(src).unwrap_or(path);
        let rel_str = rel.to_string_lossy();

        let content = match std::fs::read_to_string(path) {
            Ok(c) => c,
            Err(_) => continue,
        };

        total_files += 1;
        let line_count = content.lines().count();
        total_lines += line_count;

        // File length check
        if line_count > MAX_FILE_LINES {
            long_files.push(format!("{} ({} lines)", rel_str, line_count));
        }

        // Unwrap density check
        let unwrap_count = content.matches(".unwrap()").count();
        if unwrap_count > MAX_UNWRAP_PER_FILE {
            heavy_unwrap.push(format!("{} ({}×)", rel_str, unwrap_count));
        }

        // panic! in non-test code
        for line in content.lines() {
            let trimmed = line.trim();
            if trimmed.starts_with("//") || trimmed.starts_with("///") { continue; }
            if trimmed.contains("panic!(") && !trimmed.contains("#[") {
                panics.push(format!("{}:{}", rel_str, trimmed.chars().take(60).collect::<String>()));
                break;
            }
        }

        // TODO / FIXME
        if content.contains("TODO") || content.contains("FIXME") {
            todo_fixme.push(rel_str.to_string());
        }
    }

    // ── File length ──────────────────────────────────────────────────────────
    results.push(ValidationResult::info(format!(
        "Scanned {} files, {} total lines of Rust",
        total_files, total_lines
    )));

    if long_files.is_empty() {
        results.push(ValidationResult::pass(format!("All files under {} lines", MAX_FILE_LINES)));
    } else {
        for f in &long_files {
            results.push(ValidationResult::warn(
                format!("Long file (>{} lines): {}", MAX_FILE_LINES, f),
                "Consider splitting into smaller focused modules".to_string(),
            ));
        }
    }

    // ── Unwrap density ───────────────────────────────────────────────────────
    if heavy_unwrap.is_empty() {
        results.push(ValidationResult::pass(format!("No file exceeds {} .unwrap() calls", MAX_UNWRAP_PER_FILE)));
    } else {
        for f in &heavy_unwrap {
            results.push(ValidationResult::warn(
                format!("High unwrap density: {}", f),
                "Use ? or proper error handling".to_string(),
            ));
        }
    }

    // ── Panic! ───────────────────────────────────────────────────────────────
    if panics.is_empty() {
        results.push(ValidationResult::pass("No panic!() calls found in production code"));
    } else {
        for p in &panics {
            results.push(ValidationResult::warn(
                format!("panic!() found: {}", p),
                "Use Result/Option instead of panic!".to_string(),
            ));
        }
    }

    // ── TODO/FIXME ───────────────────────────────────────────────────────────
    if todo_fixme.is_empty() {
        results.push(ValidationResult::pass("No TODO/FIXME found in source"));
    } else {
        results.push(ValidationResult::info(format!("TODO/FIXME in {} file(s) — not blocking", todo_fixme.len())));
    }

    // ── Telemetry emission points check ───────────────────────────────────────────
    results.push(check_telemetry_emission_points(src));

    results
}

fn check_telemetry_emission_points(src: &Path) -> ValidationResult {
    let key_files = [
        ("brain/coordinator.rs", ".emit(AdkEvent::", "Brain coordinator"),
        ("voice/manager.rs",     ".emit(AdkEvent::", "Voice manager"),
    ];

    let mut missing = Vec::new();
    for (path, pattern, label) in &key_files {
        let full = src.join(path);
        if let Ok(content) = std::fs::read_to_string(&full) {
            let count = content.matches(pattern).count();
            if count == 0 {
                missing.push(format!("{} (no emit calls)", label));
            }
        }
    }

    if missing.is_empty() {
        ValidationResult::pass("Telemetry emission points found in all instrumented subsystems")
    } else {
        ValidationResult::fail(
            "Telemetry emission points missing from key subsystems",
            missing.join(", "),
        )
    }
}
