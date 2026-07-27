use crate::voice::edge::speak_edge;
use crate::voice::sapi::speak_sapi;
use std::sync::mpsc::{self, Sender};
use std::thread;
use tauri::{AppHandle, Emitter};
use tokio::runtime::Runtime;

#[derive(Clone)]
pub struct VoiceManager {
    sender: Sender<String>,
}

impl VoiceManager {
    pub fn new(app: AppHandle) -> Self {
        let (sender, receiver) = mpsc::channel::<String>();
        
        thread::spawn(move || {
            let rt = Runtime::new().unwrap();
            
            while let Ok(text) = receiver.recv() {
                let _ = app.emit("speech-started", &text);
                
                // Try Edge TTS Primary
                let text_clone = text.clone();
                let success = rt.block_on(async {
                    speak_edge(&text_clone).await.is_ok()
                });
                
                // Fallback to Windows SAPI
                if !success {
                    speak_sapi(&text);
                }
                
                let _ = app.emit("speech-ended", ());
            }
        });
        
        Self { sender }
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
