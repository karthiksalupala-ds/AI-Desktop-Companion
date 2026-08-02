use super::raw::RawObservation;
use std::sync::mpsc::Sender;
use std::thread;
use std::time::Duration;
use sysinfo::{CpuExt, System, SystemExt, NetworkExt};

/// Observes CPU and memory every 30 seconds.
/// Only reports facts — never interprets them.
pub struct SystemObserver {
    interval: Duration,
}

impl SystemObserver {
    pub fn new() -> Self {
        Self {
            interval: Duration::from_secs(30),
        }
    }

    pub fn start(self, tx: Sender<RawObservation>) {
        thread::spawn(move || {
            let mut sys = System::new_all();

            loop {
                sys.refresh_cpu();
                sys.refresh_memory();
                sys.refresh_networks();

                let cpu_pct = sys.global_cpu_info().cpu_usage();
                let used_mb = sys.used_memory() / 1_048_576; // bytes → MB
                let total_mb = sys.total_memory() / 1_048_576;

                let mut bytes_in = 0;
                let mut bytes_out = 0;
                for (_, data) in sys.networks() {
                    bytes_in += data.received();
                    bytes_out += data.transmitted();
                }

                let _ = tx.send(RawObservation::CpuUsage { percent: cpu_pct });
                let _ = tx.send(RawObservation::MemoryPressure { used_mb, total_mb });
                let _ = tx.send(RawObservation::NetworkUsage { bytes_in, bytes_out });

                thread::sleep(self.interval);
            }
        });
    }
}
