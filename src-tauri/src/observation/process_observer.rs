use crate::process_wrapper::{ProcessWrapper, RawProcessEvent, StreamKind as PwStreamKind};
use super::raw::{RawObservation, StreamKind};
use std::sync::mpsc::Sender;
use std::thread;

/// Bridges an on-demand spawned process into the ObservationBus.
/// Converts RawProcessEvent → RawObservation and forwards to obs_tx.
/// Returns the ProcessHandle for cancellation.
pub fn spawn_and_observe(
    command: String,
    args: Vec<String>,
    obs_tx: Sender<RawObservation>,
) -> crate::process_wrapper::ProcessHandle {
    let wrapper = ProcessWrapper::new(command, args);
    let (raw_tx, raw_rx) = std::sync::mpsc::channel::<RawProcessEvent>();
    let handle = wrapper.spawn(raw_tx);

    // Bridge thread: convert and forward
    thread::spawn(move || {
        while let Ok(event) = raw_rx.recv() {
            let obs = bridge(event);
            if obs_tx.send(obs).is_err() {
                break;
            }
        }
    });

    handle
}

fn bridge(event: RawProcessEvent) -> RawObservation {
    match event {
        RawProcessEvent::Started { command } =>
            RawObservation::ProcessStarted { command },
        RawProcessEvent::Output { stream, line } =>
            RawObservation::ProcessOutput {
                stream: match stream {
                    PwStreamKind::Stdout => StreamKind::Stdout,
                    PwStreamKind::Stderr => StreamKind::Stderr,
                },
                line,
            },
        RawProcessEvent::Exit { code } =>
            RawObservation::ProcessExited { code },
        RawProcessEvent::LongRunning { elapsed_secs } =>
            RawObservation::ProcessLongRunning { elapsed_secs },
        RawProcessEvent::TimedOut { elapsed_secs } =>
            RawObservation::ProcessTimedOut { elapsed_secs },
        RawProcessEvent::Silent { silent_secs } =>
            RawObservation::ProcessSilent { silent_secs },
        RawProcessEvent::Cancelled =>
            RawObservation::ProcessCancelled,
        RawProcessEvent::SpawnFailed { message } =>
            RawObservation::ProcessSpawnFailed { message },
    }
}
