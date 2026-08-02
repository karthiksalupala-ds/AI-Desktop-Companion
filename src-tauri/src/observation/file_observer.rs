use std::sync::mpsc::Sender;
use std::thread;
use notify::{Watcher, RecursiveMode, Event, Config, RecommendedWatcher};
use std::path::Path;

use super::raw::RawObservation;

pub struct FileObserver;

impl FileObserver {
    pub fn start(tx: Sender<RawObservation>, path: &str) {
        let watch_path = path.to_string();
        
        thread::Builder::new()
            .name("file-observer".to_string())
            .spawn(move || {
                let (notify_tx, notify_rx) = std::sync::mpsc::channel();
                
                let mut watcher = RecommendedWatcher::new(
                    notify_tx,
                    Config::default()
                ).expect("Failed to create file watcher");
                
                println!("FileObserver started watching: {}", watch_path);
                watcher.watch(Path::new(&watch_path), RecursiveMode::Recursive)
                    .expect("Failed to watch directory");
                    
                let mut last_notified: std::collections::HashMap<String, std::time::Instant> = std::collections::HashMap::new();
                let debounce_dur = std::time::Duration::from_secs(2);
                    
                for res in notify_rx {
                    if let Ok(Event { kind, paths, .. }) = res {
                        println!("notify event: {:?}", kind);
                        if kind.is_modify() || kind.is_create() {
                            for p in paths {
                                if let Some(path_str) = p.to_str() {
                                    if path_str.contains("\\target\\") || path_str.contains("\\.git\\") || path_str.contains("\\node_modules\\") || path_str.ends_with(".log") {
                                        continue;
                                    }
                                    let now = std::time::Instant::now();
                                    if let Some(&last) = last_notified.get(path_str) {
                                        if now.duration_since(last) < debounce_dur {
                                            continue;
                                        }
                                    }
                                    last_notified.insert(path_str.to_string(), now);
                                    
                                    let snippet = std::fs::read_to_string(path_str).ok().map(|c| {
                                        if c.len() > 1000 {
                                            format!("{}...", &c[..1000])
                                        } else {
                                            c
                                        }
                                    });
                                    let _ = tx.send(RawObservation::FileSaved {
                                        path: path_str.to_string(),
                                        snippet,
                                    });
                                }
                            }
                        }
                    }
                }
            })
            .expect("failed to spawn file observer thread");
    }
}
