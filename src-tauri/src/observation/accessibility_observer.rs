use std::sync::mpsc::Sender;
use std::thread;
use std::time::Duration;
use crate::observation::raw::RawObservation;

pub struct AccessibilityObserver;

impl AccessibilityObserver {
    pub fn new() -> Self {
        Self
    }

    pub fn start(self, _tx: Sender<RawObservation>) {
        thread::Builder::new()
            .name("accessibility-observer".to_string())
            .spawn(move || {
                // TODO: Implement UI Automation / Accessibility API hooks
                loop {
                    thread::sleep(Duration::from_secs(60));
                }
            })
            .expect("failed to spawn accessibility observer thread");
    }
}
