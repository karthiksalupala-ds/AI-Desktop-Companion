use std::sync::mpsc::Sender;
use std::thread;
use std::time::Duration;
use crate::observation::raw::RawObservation;

pub struct TerminalObserver;

impl TerminalObserver {
    pub fn new() -> Self {
        Self
    }

    pub fn start(self, _tx: Sender<RawObservation>) {
        thread::Builder::new()
            .name("terminal-observer".to_string())
            .spawn(move || {
                // TODO: Implement standalone terminal tracking (PTY integration)
                loop {
                    thread::sleep(Duration::from_secs(60));
                }
            })
            .expect("failed to spawn terminal observer thread");
    }
}
