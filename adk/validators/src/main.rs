// ADK Validators — Architecture, quality, and coupling validation
// Standalone Rust CLI — reads src-tauri/src as text, reports violations.

mod architecture;
mod quality;
mod coupling;

use colored::Colorize;
use std::path::PathBuf;
use std::time::Instant;

fn main() {
    let t0 = Instant::now();

    println!("{}", "═".repeat(70).bright_blue());
    println!("{}", "  ADK Validators — AI Desktop Companion".bright_white().bold());
    println!("{}", "  Enterprise-Grade Architecture & Quality Gates".bright_black());
    println!("{}", "═".repeat(70).bright_blue());
    println!();

    // Locate src-tauri/src relative to this binary's manifest
    // When run with `cargo run` from adk/validators/, workspace root is ../../
    let src_root = locate_src_root();
    println!("  Source root: {}", src_root.display().to_string().bright_black());
    println!();

    let mut total_pass = 0usize;
    let mut total_fail = 0usize;

    // ── Run all validators ──────────────────────────────────────────────────
    let sections: Vec<(&str, Vec<ValidationResult>)> = vec![
        ("Architecture Rules",   architecture::validate(&src_root)),
        ("Quality Gates",         quality::validate(&src_root)),
        ("Coupling Analysis",     coupling::validate(&src_root)),
    ];

    for (section, results) in &sections {
        println!("{}", format!("  ▶ {}", section).bright_cyan().bold());
        println!("{}", "─".repeat(60).bright_black());

        for r in results {
            match r.status {
                Status::Pass => {
                    println!("    {} {}", "✓".green(), r.message);
                    total_pass += 1;
                }
                Status::Warn => {
                    println!("    {} {} — {}", "⚠".yellow(), r.message.yellow(), r.detail.bright_black());
                    total_pass += 1; // warnings don't count as failures
                }
                Status::Fail => {
                    println!("    {} {}", "✗".red().bold(), r.message.red().bold());
                    if !r.detail.is_empty() {
                        println!("      {}", r.detail.bright_black());
                    }
                    total_fail += 1;
                }
                Status::Info => {
                    println!("    {} {}", "ℹ".bright_blue(), r.message.bright_black());
                }
            }
        }
        println!();
    }

    // ── Summary ─────────────────────────────────────────────────────────────
    let elapsed = t0.elapsed();
    println!("{}", "═".repeat(70).bright_blue());

    if total_fail == 0 {
        println!(
            "  {}  {} passed · {} failed · {:.1}ms",
            "PASS".on_green().black().bold(),
            total_pass.to_string().green(),
            "0".green(),
            elapsed.as_secs_f64() * 1000.0
        );
        println!("{}", "  All architecture and quality gates passed.".green());
    } else {
        println!(
            "  {}  {} passed · {} failed · {:.1}ms",
            "FAIL".on_red().white().bold(),
            total_pass.to_string().green(),
            total_fail.to_string().red().bold(),
            elapsed.as_secs_f64() * 1000.0
        );
        println!("{}", format!("  {} gates failed — see details above.", total_fail).red());
        std::process::exit(1);
    }

    println!("{}", "═".repeat(70).bright_blue());
}

// ── Shared types ─────────────────────────────────────────────────────────────

#[derive(Debug)]
pub enum Status { Pass, Warn, Fail, Info }

#[derive(Debug)]
pub struct ValidationResult {
    pub status:  Status,
    pub message: String,
    pub detail:  String,
}

impl ValidationResult {
    pub fn pass(msg: impl Into<String>) -> Self {
        Self { status: Status::Pass, message: msg.into(), detail: String::new() }
    }
    pub fn fail(msg: impl Into<String>, detail: impl Into<String>) -> Self {
        Self { status: Status::Fail, message: msg.into(), detail: detail.into() }
    }
    pub fn warn(msg: impl Into<String>, detail: impl Into<String>) -> Self {
        Self { status: Status::Warn, message: msg.into(), detail: detail.into() }
    }
    pub fn info(msg: impl Into<String>) -> Self {
        Self { status: Status::Info, message: msg.into(), detail: String::new() }
    }
}

fn locate_src_root() -> PathBuf {
    // Strategy: walk up from current dir until we find src-tauri/
    let mut dir = std::env::current_dir().unwrap_or_default();
    for _ in 0..6 {
        let candidate = dir.join("src-tauri").join("src");
        if candidate.exists() {
            return candidate;
        }
        dir = match dir.parent() {
            Some(p) => p.to_path_buf(),
            None => break,
        };
    }
    // Fallback: assume run from project root
    PathBuf::from("../../src-tauri/src")
}
