use std::sync::mpsc::Sender;
use std::thread;
use std::time::Duration;
use crate::observation::raw::RawObservation;

pub struct NotificationObserver;

impl NotificationObserver {
    pub fn new() -> Self {
        Self
    }

    pub fn start(self, _tx: Sender<RawObservation>) {
        thread::Builder::new()
            .name("notification-observer".to_string())
            .spawn(move || {
                // TODO: Implement OS-level notification polling
                loop {
                    thread::sleep(Duration::from_secs(60));
                }
            })
            .expect("failed to spawn notification observer thread");
    }
}
