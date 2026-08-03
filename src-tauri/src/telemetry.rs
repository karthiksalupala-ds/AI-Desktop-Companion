use serde::{Deserialize, Serialize};
use std::net::UdpSocket;
use std::sync::Arc;
use tokio::sync::broadcast;

/// Telemetry Event Bus — read-only instrumentation layer.
#[derive(Clone)]
pub struct DevBus {
    pub tx: broadcast::Sender<AdkEvent>,
}

impl DevBus {
    pub fn new() -> Self {
        let (tx, _) = broadcast::channel(1024);
        Self { tx }
    }

    pub fn emit(&self, event: AdkEvent) {
        let _ = self.tx.send(event);
    }

    pub fn receiver_count(&self) -> usize {
        self.tx.receiver_count()
    }
}

#[derive(Serialize)]
pub struct Envelope {
    #[serde(flatten)]
    pub event: AdkEvent,
    pub ts: u64,
}

/// Start the UDP telemetry emitter in the background.
/// It listens to the DevBus and sends JSON packets to 127.0.0.1:4823
pub fn start(bus: DevBus) {
    let mut rx = bus.tx.subscribe();
    
    std::thread::spawn(move || {
        let socket = match UdpSocket::bind("127.0.0.1:0") {
            Ok(s) => s,
            Err(_) => return,
        };
        
        let target = "127.0.0.1:4823";
        
        // Blocking receiver loop in a dedicated thread
        let rt = tokio::runtime::Builder::new_current_thread().enable_all().build().unwrap();
        rt.block_on(async move {
            while let Ok(evt) = rx.recv().await {
                // Attach current timestamp
                let env = Envelope { event: evt, ts: now_ms() };
                let json = match serde_json::to_string(&env) {
                    Ok(j) => j,
                    Err(_) => continue,
                };
                
                // Fire and forget via UDP. Zero blocking of production app.
                let _ = socket.send_to(json.as_bytes(), target);
            }
        });
    });
}

// ── Event Definitions ────────────────────────────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "event")]
pub enum AdkEvent {
    #[serde(rename = "brain_tick")]
    BrainTick { tick_type: String, duration_ms: f64 },
    
    #[serde(rename = "brain_decision")]
    BrainDecision {
        all_scores: Vec<BehaviorScore>,
        winner: String,
        winner_score: f32,
        rejected_top3: Vec<BehaviorScore>,
        confidence: f32,
        is_override: bool,
        needs_llm: bool,
        needs_voice: bool,
        needs_anim: bool,
    },
    
    #[serde(rename = "emotion_changed")]
    EmotionChanged { mood: String, intensity: f32, valence: f32, trigger: String },
    
    #[serde(rename = "needs_update")]
    NeedsUpdate { needs: NeedsAdkSnapshot },
    
    #[serde(rename = "world_state_update")]
    WorldStateUpdate { snapshot: WorldStateSnapshot },
    
    #[serde(rename = "signal_emitted")]
    SignalEmitted { signal: String, confidence: f64 },
    
    #[serde(rename = "llm_requested")]
    LlmRequested { behavior: String, task_hint: String, prompt_chars: usize },
    
    #[serde(rename = "llm_skipped")]
    LlmSkipped { behavior: String, reason: String },
    
    #[serde(rename = "llm_response")]
    LlmResponse { behavior: String, latency_ms: u64, action: String, speech: Option<String>, intent: String, emotion: String },
    
    #[serde(rename = "llm_error")]
    LlmError { behavior: String, error: String },
    
    #[serde(rename = "voice_start")]
    VoiceStart { text: String, provider: String },
    
    #[serde(rename = "voice_end")]
    VoiceEnd { duration_ms: u64, success: bool },
    
    #[serde(rename = "voice_fallback")]
    VoiceFallback { from: String, to: String, text: String },
    
    #[serde(rename = "animation_selected")]
    AnimationSelected { behavior: String, animation: String, pool_size: usize },
    
    #[serde(rename = "ide_connected")]
    IdeConnected,
    
    #[serde(rename = "ide_disconnected")]
    IdeDisconnected { reason: String },
    
    #[serde(rename = "ide_event_received")]
    IdeEventReceived { event_type: String, file: Option<String>, line: Option<u32> },
    
    #[serde(rename = "observation_ingested")]
    ObservationIngested { kind: String, summary: String },
    
    #[serde(rename = "system_metrics")]
    SystemMetrics { cpu_percent: f32, ram_mb: u64 },
    
    #[serde(rename = "memory_recorded")]
    MemoryRecorded { tag: String, short_term_count: usize, session_greeted: bool, session_celebrated: bool },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BehaviorScore {
    pub behavior: String,
    pub score: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NeedsAdkSnapshot {
    pub rest: f32,
    pub attention: f32,
    pub curiosity: f32,
    pub activity: f32,
    pub social: f32,
    pub energy: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorldStateSnapshot {
    pub active_app: String,
    pub active_window_title: String,
    pub idle_secs: u64,
    pub cpu_percent: f32,
    pub used_memory_mb: u64,
    pub is_coding: bool,
    pub is_browsing: bool,
    pub is_terminal: bool,
    pub active_ide_file: Option<String>,
    pub cursor_line: Option<u32>,
    pub error_count: u32,
    pub warning_count: u32,
    pub active_signals: Vec<String>,
}

pub fn now_ms() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis() as u64
}
