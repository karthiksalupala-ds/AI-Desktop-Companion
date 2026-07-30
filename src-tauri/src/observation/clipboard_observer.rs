use std::sync::mpsc::Sender;
use std::thread;
use std::time::Duration;
use crate::observation::raw::RawObservation;

pub struct ClipboardObserver;

impl ClipboardObserver {
    pub fn new() -> Self {
        Self
    }

    pub fn start(self, _tx: Sender<RawObservation>) {
        thread::Builder::new()
            .name("clipboard-observer".to_string())
            .spawn(move || {
                // TODO: Implement OS-level clipboard polling/hooks
                loop {
                    thread::sleep(Duration::from_secs(60));
                }
            })
            .expect("failed to spawn clipboard observer thread");
    }
}
