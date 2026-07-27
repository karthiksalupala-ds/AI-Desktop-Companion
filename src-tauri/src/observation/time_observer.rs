use super::raw::RawObservation;
use std::sync::mpsc::Sender;
use std::thread;
use std::time::Duration;

/// Observes the current local hour once per minute.
/// Allows the brain to detect late-night and early-morning context.
pub struct TimeObserver {
    interval: Duration,
}

impl TimeObserver {
    pub fn new() -> Self {
        Self {
            interval: Duration::from_secs(60),
        }
    }

    pub fn start(self, tx: Sender<RawObservation>) {
        thread::spawn(move || {
            loop {
                let hour = local_hour();
                let _ = tx.send(RawObservation::ClockTick { hour });
                thread::sleep(self.interval);
            }
        });
    }
}

fn local_hour() -> u8 {
    use chrono::Timelike;
    chrono::Local::now().hour() as u8
}
