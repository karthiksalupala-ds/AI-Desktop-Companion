use std::sync::mpsc::Sender;
use std::thread;
use std::time::Duration;
use crate::observation::raw::RawObservation;

pub struct BrowserObserver;

impl BrowserObserver {
    pub fn new() -> Self {
        Self
    }

    pub fn start(self, _tx: Sender<RawObservation>) {
        thread::Builder::new()
            .name("browser-observer".to_string())
            .spawn(move || {
                // TODO: Implement OS-level browser tracking or extension integration
                loop {
                    thread::sleep(Duration::from_secs(60));
                }
            })
            .expect("failed to spawn browser observer thread");
    }
}
