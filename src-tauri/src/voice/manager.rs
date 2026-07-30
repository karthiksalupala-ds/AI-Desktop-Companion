use crate::voice::edge::speak_edge;
use crate::voice::sapi::speak_sapi;
use crate::telemetry::{AdkEvent, DevBus};
use std::sync::mpsc::{self, Sender};
use std::thread;
use std::time::Instant;
use tauri::{AppHandle, Emitter};
use tokio::runtime::Runtime;

#[derive(Clone)]
pub struct VoiceManager {
    sender: Sender<String>,
    // ADK: developer bus (additive — does not affect voice logic)
    adk: Option<DevBus>,
}

impl VoiceManager {
    /// Original constructor — production path, no ADK.
    pub fn new(app: AppHandle) -> Self {
        Self::build(app, None)
    }

    /// ADK-instrumented constructor — used when DevBus is available.
    pub fn new_with_adk(app: AppHandle, adk: DevBus) -> Self {
        Self::build(app, Some(adk))
    }

    fn build(app: AppHandle, adk: Option<DevBus>) -> Self {
        let (sender, receiver) = mpsc::channel::<String>();
        let adk_thread = adk.clone();

        thread::spawn(move || {
            let rt = Runtime::new().unwrap();

            while let Ok(text) = receiver.recv() {
                let _ = app.emit("speech-started", &text);

                // ADK: Voice queued event
                if let Some(ref bus) = adk_thread {
                    bus.emit(AdkEvent::VoiceStart {
                        text:     text.clone(),
                        provider: "edge_tts".to_string(),
                        
                    });
                }

                let t0 = Instant::now();

                // Try Edge TTS Primary
                let text_clone = text.clone();
                let success = rt.block_on(async {
                    speak_edge(&text_clone).await.is_ok()
                });

                // Fallback to Windows SAPI
                if !success {
                    // ADK: Voice fallback event
                    if let Some(ref bus) = adk_thread {
                        bus.emit(AdkEvent::VoiceFallback {
                            from: "edge_tts".to_string(),
                            to:   "sapi".to_string(),
                            text: text.clone(),
                            
                        });
                    }
                    speak_sapi(&text);
                }

                let duration_ms = t0.elapsed().as_millis() as u64;

                let _ = app.emit("speech-ended", ());

                // ADK: Voice completed event
                if let Some(ref bus) = adk_thread {
                    bus.emit(AdkEvent::VoiceEnd {
                        duration_ms,
                        success,
                        
                    });
                }
            }
        });

        Self { sender, adk }
    }

    pub fn speak(&self, text: impl Into<String>) {
        let text = Self::sanitize(text.into());
        if !text.is_empty() {
            let _ = self.sender.send(text);
        }
    }

    fn sanitize(text: String) -> String {
        let mut clean: String = text.chars().filter(|c| !c.is_control()).collect();
        clean.truncate(180);
        clean.trim().to_string()
    }
}
