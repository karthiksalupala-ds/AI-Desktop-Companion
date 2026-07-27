use std::sync::mpsc::Sender;
use std::thread;
use std::time::Duration;
use windows::Win32::System::SystemInformation::GetTickCount;
use windows::Win32::UI::Input::KeyboardAndMouse::{GetLastInputInfo, LASTINPUTINFO};

use super::raw::RawObservation;

pub struct IdleObserver {
    last_idle_secs: u64,
}

impl IdleObserver {
    pub fn new() -> Self {
        Self {
            last_idle_secs: 0,
        }
    }

    pub fn start(mut self, tx: Sender<RawObservation>) {
        thread::Builder::new()
            .name("idle-observer".to_string())
            .spawn(move || {
                loop {
                    self.tick(&tx);
                    thread::sleep(Duration::from_secs(1));
                }
            })
            .expect("failed to spawn idle observer thread");
    }

    fn tick(&mut self, tx: &Sender<RawObservation>) {
        unsafe {
            let mut lii = LASTINPUTINFO {
                cbSize: std::mem::size_of::<LASTINPUTINFO>() as u32,
                dwTime: 0,
            };

            if GetLastInputInfo(&mut lii).as_bool() {
                let current_tick = GetTickCount();
                // Both are in milliseconds. Wrap-around is handled by normal modulo arithmetic if we just subtract.
                let elapsed_ms = current_tick.wrapping_sub(lii.dwTime);
                let idle_secs = (elapsed_ms / 1000) as u64;

                if idle_secs > 0 && idle_secs % 60 == 0 && self.last_idle_secs != idle_secs {
                    let _ = tx.send(RawObservation::UserIdleSeconds { secs: idle_secs });
                }

                if idle_secs == 0 && self.last_idle_secs > 60 {
                    let _ = tx.send(RawObservation::UserResumed);
                }

                self.last_idle_secs = idle_secs;
            }
        }
    }
}
