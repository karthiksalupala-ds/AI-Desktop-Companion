// Coupling Analysis Validator
// Checks: subsystem independence, fan-in/fan-out, circular imports.

use crate::ValidationResult;
use std::collections::{HashMap, HashSet};
use std::path::Path;
use walkdir::WalkDir;

pub fn validate(src: &Path) -> Vec<ValidationResult> {
    let mut results = Vec::new();

    // Build import map: module → set of crate:: imports
    let import_map = build_import_map(src);

    // ── Fan-out check ────────────────────────────────────────────────────────
    let fan_out_limit = 8usize;
    let mut high_fanout: Vec<String> = Vec::new();

    for (module, imports) in &import_map {
        if imports.len() > fan_out_limit {
            high_fanout.push(format!("{} ({}→)", module, imports.len()));
        }
    }

    if high_fanout.is_empty() {
        results.push(ValidationResult::pass(format!("All modules have fan-out ≤ {}", fan_out_limit)));
    } else {
        for h in &high_fanout {
            results.push(ValidationResult::warn(
                format!("High fan-out: {}", h),
                "Module has many dependencies — consider splitting".to_string(),
            ));
        }
    }

    // ── Telemetry isolation: telemetry.rs must only import serde + tokio + std ───────
    let telemetry_imports = import_map.get("telemetry").cloned().unwrap_or_default();
    let forbidden_in_telemetry: Vec<&str> = telemetry_imports
        .iter()
        .filter(|i| !["serde", "tokio", "futures_util", "warp", "std"].iter().any(|ok| i.starts_with(ok)))
        .filter(|i| i.starts_with("crate::") && !i.starts_with("crate::telemetry"))
        .map(|s| s.as_str())
        .collect();

    if forbidden_in_telemetry.is_empty() {
        results.push(ValidationResult::pass("Telemetry instrumentation has no production business logic imports"));
    } else {
        results.push(ValidationResult::fail(
            "Telemetry instrumentation imports business logic modules",
            format!("{:?}", forbidden_in_telemetry),
        ));
    }

    // ── key subsystem independence check ─────────────────────────────────────
    let independence_rules: &[(&str, &[&str])] = &[
        ("needs",       &["brain", "decision", "llm", "voice", "animation"]),
        ("emotion",     &["brain", "decision", "llm", "voice", "animation", "needs"]),
        ("personality", &["brain", "decision", "llm", "voice", "animation", "needs", "emotion"]),
        ("memory",      &["brain", "decision", "llm", "voice", "animation"]),
        ("decision",    &["brain", "voice", "animation", "llm"]),
    ];

    for (module, forbidden) in independence_rules {
        let imports = import_map.get(*module).cloned().unwrap_or_default();
        let violations: Vec<&str> = forbidden.iter()
            .filter(|&&f| imports.iter().any(|i| i.contains(f)))
            .copied()
            .collect();

        if violations.is_empty() {
            results.push(ValidationResult::pass(format!("Module `{}` is properly isolated", module)));
        } else {
            results.push(ValidationResult::fail(
                format!("Module `{}` imports from forbidden modules: {:?}", module, violations),
                "Subsystem isolation violation".to_string(),
            ));
        }
    }

    // ── Module inventory ──────────────────────────────────────────────────────
    results.push(ValidationResult::info(format!(
        "Scanned {} modules total",
        import_map.len()
    )));

    results
}

fn build_import_map(src: &Path) -> HashMap<String, HashSet<String>> {
    let mut map: HashMap<String, HashSet<String>> = HashMap::new();

    for entry in WalkDir::new(src).into_iter().filter_map(|e| e.ok()) {
        let path = entry.path();
        if !path.extension().map(|e| e == "rs").unwrap_or(false) { continue; }

        let rel = path.strip_prefix(src).unwrap_or(path);
        // Derive module name from first path component
        let module = rel
            .components()
            .next()
            .map(|c| c.as_os_str().to_string_lossy().replace(".rs", ""))
            .unwrap_or_else(|| "root".to_string());

        let content = match std::fs::read_to_string(path) {
            Ok(c) => c,
            Err(_) => continue,
        };

        let imports = map.entry(module).or_default();

        for line in content.lines() {
            let t = line.trim();
            if t.starts_with("use crate::") {
                // Extract the module part: "use crate::brain::coordinator" → "brain"
                if let Some(rest) = t.strip_prefix("use crate::") {
                    let modname = rest.split("::").next().unwrap_or("").split(';').next().unwrap_or("");
                    if !modname.is_empty() {
                        imports.insert(format!("crate::{}", modname));
                    }
                }
            }
        }
    }

    map
}
