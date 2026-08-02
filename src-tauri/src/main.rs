#![allow(dead_code, unused_imports, unused_variables)]

// ── Telemetry Instrumentation ────────────────────────────────────────────────
// Zero-overhead UDP emission for the ADK Dashboard.
mod telemetry;

// ── Module declarations ──────────────────────────────────────────────────────
mod animation;
mod behavior;
mod brain;
mod context;
mod decision;
mod emotion;
mod fusion;
mod llm;
mod memory;
mod needs;
mod observation;
mod personality;
mod process_wrapper;
mod speech;
mod voice;

// ── Imports ──────────────────────────────────────────────────────────────────
use crate::{
    animation::read_animation_file,
    brain::BrainCoordinator,
    llm::{openrouter::OpenRouterProvider, AiOrchestrator, LlmProvider},
    observation::{
        file_observer::FileObserver, process_observer::spawn_and_observe, raw::RawObservation,
        system_observer::SystemObserver, time_observer::TimeObserver,
        window_observer::WindowObserver,
    },
    personality::PersonalityProfile,
    process_wrapper::ProcessHandle,
    speech::SpeechEngine,
    voice::Voice,
};
use std::{
    sync::{mpsc, Arc, Mutex},
    thread,
};
use tauri::{AppHandle, Emitter, Manager, State};
use crate::telemetry::{AdkEvent, DevBus};

// ── App State ────────────────────────────────────────────────────────────────

struct AppState {
    obs_tx: mpsc::Sender<RawObservation>,
    process: Arc<Mutex<Option<ProcessHandle>>>,
    pending_user_query: Arc<Mutex<Option<String>>>,
    pending_critical_event: Arc<Mutex<Option<String>>>,
}

// ── Tauri Commands ────────────────────────────────────────────────────────────

/// Launch a child process and route its output into the brain's observation bus.
#[tauri::command]
fn run_ai_process(
    command: String,
    args: Vec<String>,
    state: State<'_, AppState>,
) -> Result<String, String> {
    if command.trim().is_empty() {
        return Err("Command is required.".to_string());
    }

    let obs_tx = state.obs_tx.clone();
    let handle = spawn_and_observe(command, args, obs_tx);

    let mut proc = state.process.lock().map_err(|_| "Lock error".to_string())?;
    if let Some(existing) = proc.take() {
        existing.cancel();
    }
    *proc = Some(handle);

    Ok("Process started.".to_string())
}

/// Cancel the currently running process.
#[tauri::command]
fn cancel_ai_process(state: State<'_, AppState>) -> Result<String, String> {
    let mut proc = state.process.lock().map_err(|_| "Lock error".to_string())?;
    if let Some(handle) = proc.take() {
        handle.cancel();
        Ok("Cancelled.".to_string())
    } else {
        Ok("No process running.".to_string())
    }
}

/// Called from the frontend to report user activity levels.
/// idle_secs = 0 means user is actively interacting right now.
#[tauri::command]
fn report_user_activity(idle_secs: u64, state: State<'_, AppState>) {
    let obs = if idle_secs == 0 {
        RawObservation::UserResumed
    } else {
        RawObservation::UserIdleSeconds { secs: idle_secs }
    };
    let _ = state.obs_tx.send(obs);
}

/// Poke the companion — signals the user is present.
#[tauri::command]
fn poke_pet(state: State<'_, AppState>) {
    let _ = state.obs_tx.send(RawObservation::UserResumed);
}

/// Manually trigger a specific animation (from the Animation Studio UI).
#[tauri::command]
fn play_pet_animation(animation: String, app: AppHandle) -> Result<(), String> {
    let _ = app.emit("play-animation", animation);
    Ok(())
}

/// Move the window by (dx, dy) pixels.
#[tauri::command]
fn move_window_relative(dx: i32, dy: i32, app: AppHandle) -> Result<(), String> {
    if let Some(window) = app.get_webview_window("main") {
        if let Ok(pos) = window.outer_position() {
            let new_x = pos.x + dx;
            let new_y = pos.y + dy;
            let _ = window.set_position(tauri::PhysicalPosition::new(new_x, new_y));
            if dx != 0 || dy != 0 {
                println!("[NAV-DEBUG] New window position: x={} y={}", new_x, new_y);
            }
        }
    }
    Ok(())
}

/// Send a text message to the pet. (DEPRECATED - use user_query instead)
#[deprecated = "Use user_query which implements proper override tiering"]
#[tauri::command]
fn send_user_message(text: String, state: State<'_, AppState>) {
    if !text.trim().is_empty() {
        let _ = state.obs_tx.send(RawObservation::UserMessage { text });
    }
}

/// Send a high-priority user query that bypasses ambient scoring.
#[tauri::command]
fn user_query(text: String, state: State<'_, AppState>) {
    if !text.trim().is_empty() {
        if let Ok(mut pending) = state.pending_user_query.lock() {
            if let Some(ref old_query) = *pending {
                eprintln!("Overwriting unconsumed user query: {}", old_query);
            }
            *pending = Some(text);
        }
        // Force the brain loop to wake up immediately and process the override
        let _ = state.obs_tx.send(RawObservation::UserResumed);
    }
}

#[derive(serde::Serialize, Clone)]
#[serde(rename_all = "camelCase")]
struct NavigatePayload {
    target_x: i32,
    target_y: i32,
    behavior: String,
}

#[tauri::command]
fn test_navigation(app: AppHandle) {
    println!("[NAV-DEBUG] TEST NAV CLICKED (backend)");
    if let Some(window) = app.get_webview_window("main") {
        if let Ok(pos) = window.outer_position() {
            println!("[NAV-DEBUG] Raw OS window bounds: x={} y={}", pos.x, pos.y);
            // Move 400 pixels to the right
            let target_x = pos.x + 400;
            println!("[NAV-DEBUG] Calculated physical target: {}", target_x);
            
            let scale_factor = window.scale_factor().unwrap_or(1.0);
            let logical_current_x = (pos.x as f64 / scale_factor).round() as i32;
            let logical_target_x = (target_x as f64 / scale_factor).round() as i32;
            println!("[NAV-DEBUG] Converted logical targetX: {}", logical_target_x);
            
            println!("[NAV-DEBUG] Emitting navigate-to-window: targetX={}", logical_target_x);
            let _ = app.emit("navigate-to-window", NavigatePayload {
                target_x: logical_target_x,
                target_y: pos.y, // Not really used in frontend yet
                behavior: "TestNavigation".to_string(),
            });
        }
    }
}

// ── App Entry Point ───────────────────────────────────────────────────────────

fn main() {
    dotenvy::dotenv().ok();

    // ── Telemetry: Create shared event bus ───────────────────────────────────
    let dev_bus = DevBus::new();
    telemetry::start(dev_bus.clone());

    tauri::Builder::default()
        .setup(move |app| {
            // ── Observation & Fusion buses ─────────────────────────────────────────
            let (obs_tx, obs_rx) = mpsc::channel::<RawObservation>();
            let (fusion_tx, fusion_rx) = mpsc::channel::<crate::fusion::FusionUpdate>();

            // Start background observers
            SystemObserver::new().start(obs_tx.clone());
            TimeObserver::new().start(obs_tx.clone());
            WindowObserver::new().start(obs_tx.clone());
            crate::observation::IdleObserver::new().start(obs_tx.clone());
            crate::observation::IdeServer::start(obs_tx.clone());
            
            // Start scaffolded OS observers
            crate::observation::ClipboardObserver::new().start(obs_tx.clone());
            crate::observation::BrowserObserver::new().start(obs_tx.clone());
            crate::observation::NotificationObserver::new().start(obs_tx.clone());
            crate::observation::AccessibilityObserver::new().start(obs_tx.clone());
            crate::observation::TerminalObserver::new().start(obs_tx.clone());

            // Watch the project workspace for file changes
            if let Ok(current_dir) = std::env::current_dir() {
                let mut watch_dir = current_dir.clone();
                if current_dir.ends_with("src-tauri") {
                    if let Some(parent) = current_dir.parent() {
                        watch_dir = parent.to_path_buf();
                    }
                }
                if let Some(path_str) = watch_dir.to_str() {
                    FileObserver::start(obs_tx.clone(), path_str);
                }
            }

            // ── Speech engine ────────────────────────────────────────────────
            let voice = Voice::new_with_adk(app.handle().clone(), dev_bus.clone());
            let speech = SpeechEngine::new(voice);

            // ── Context Fusion Engine ────────────────────────────────────────
            crate::fusion::ContextFusionEngine::new(obs_rx, fusion_tx, dev_bus.clone()).start();

            // ── Brain coordinator ────────────────────────────────────────────
            let personality = PersonalityProfile::default();

            // ── AI Orchestrator ───────────────────────────────────────────────
            // Attempt to create the OpenRouter provider if an API key is available
            let provider = OpenRouterProvider::new("openrouter/free");
            let orchestrator = provider
                .map(|p| Arc::new(p) as Arc<dyn LlmProvider>)
                .and_then(|p| AiOrchestrator::new(p))
                .map(Arc::new);

            let pending_user_query = Arc::new(Mutex::new(None));
            let pending_critical_event = Arc::new(Mutex::new(None));

            let brain = BrainCoordinator::new(
                app.handle().clone(),
                fusion_rx,
                obs_tx.clone(),
                speech,
                personality,
                orchestrator,
                dev_bus.clone(), // Telemetry: additive only
                pending_user_query.clone(),
                pending_critical_event.clone(),
            );

            // Run brain on a dedicated background thread
            thread::Builder::new()
                .name("ai-brain".to_string())
                .spawn(move || brain.run())
                .expect("failed to spawn brain thread");

            // ── App state ────────────────────────────────────────────────────
            app.manage(AppState {
                obs_tx,
                process: Arc::new(Mutex::new(None)),
                pending_user_query,
                pending_critical_event,
            });

            // ── Window setup ─────────────────────────────────────────────────
            if let Some(window) = app.get_webview_window("main") {
                let _ = window.set_always_on_top(true);
                let _ = window.set_decorations(false);
            }

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            run_ai_process,
            cancel_ai_process,
            report_user_activity,
            poke_pet,
            play_pet_animation,
            move_window_relative,
            user_query,
            test_navigation,
            crate::animation::read_animation_file,
        ])
        .run(tauri::generate_context!())
        .expect("failed to run AI companion");
}
