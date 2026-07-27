use serde::Serialize;
use std::{
    io::{BufRead, BufReader},
    process::{Child, Command, Stdio},
    sync::{
        atomic::{AtomicBool, Ordering},
        mpsc::Sender,
        Arc, Mutex,
    },
    thread,
    time::{Duration, Instant},
};

const POLL_INTERVAL: Duration = Duration::from_secs(1);
const LONG_RUNNING_AFTER: Duration = Duration::from_secs(60);
const NO_ACTIVITY_AFTER: Duration = Duration::from_secs(120);
const TIMEOUT_AFTER: Duration = Duration::from_secs(15 * 60);

#[derive(Debug, Clone, Serialize)]
pub enum StreamKind {
    Stdout,
    Stderr,
}

#[derive(Debug, Clone, Serialize)]
pub enum RawProcessEvent {
    Started {
        command: String,
    },
    Output {
        stream: StreamKind,
        line: String,
    },
    Exit {
        code: Option<i32>,
    },
    LongRunning {
        elapsed_secs: u64,
    },
    TimedOut {
        elapsed_secs: u64,
    },
    Silent {
        silent_secs: u64,
    },
    Cancelled,
    SpawnFailed {
        message: String,
    },
}

pub struct ProcessHandle {
    child: Arc<Mutex<Option<Child>>>,
    cancel: Arc<AtomicBool>,
}

impl ProcessHandle {
    pub fn cancel(&self) {
        self.cancel.store(true, Ordering::Relaxed);

        if let Ok(mut guard) = self.child.lock() {
            if let Some(child) = guard.as_mut() {
                let _ = child.kill();
            }
        }
    }
}

pub struct ProcessWrapper {
    command: String,
    args: Vec<String>,
    long_running_after: Duration,
    no_activity_after: Duration,
    timeout_after: Duration,
}

impl ProcessWrapper {
    pub fn new(command: String, args: Vec<String>) -> Self {
        Self {
            command,
            args,
            long_running_after: LONG_RUNNING_AFTER,
            no_activity_after: NO_ACTIVITY_AFTER,
            timeout_after: TIMEOUT_AFTER,
        }
    }

    pub fn spawn(self, events: Sender<RawProcessEvent>) -> ProcessHandle {
        let child_slot = Arc::new(Mutex::new(None));
        let cancel = Arc::new(AtomicBool::new(false));
        let child_for_thread = Arc::clone(&child_slot);
        let cancel_for_thread = Arc::clone(&cancel);

        thread::spawn(move || {
            let mut command = Command::new(&self.command);
            command
                .args(&self.args)
                .stdin(Stdio::null())
                .stdout(Stdio::piped())
                .stderr(Stdio::piped());

            let mut child = match command.spawn() {
                Ok(child) => child,
                Err(error) => {
                    let _ = events.send(RawProcessEvent::SpawnFailed {
                        message: error.to_string(),
                    });
                    return;
                }
            };

            let stdout = child.stdout.take();
            let stderr = child.stderr.take();

            if let Ok(mut guard) = child_for_thread.lock() {
                *guard = Some(child);
            }

            let _ = events.send(RawProcessEvent::Started {
                command: self.command.clone(),
            });

            let last_output = Arc::new(Mutex::new(Instant::now()));

            if let Some(stdout) = stdout {
                spawn_reader(
                    stdout,
                    StreamKind::Stdout,
                    events.clone(),
                    Arc::clone(&last_output),
                );
            }

            if let Some(stderr) = stderr {
                spawn_reader(
                    stderr,
                    StreamKind::Stderr,
                    events.clone(),
                    Arc::clone(&last_output),
                );
            }

            let started = Instant::now();
            let mut long_running_sent = false;
            let mut timeout_sent = false;
            let mut last_reported_silence_for: Option<Instant> = None;

            loop {
                if cancel_for_thread.load(Ordering::Relaxed) {
                    if let Ok(mut guard) = child_for_thread.lock() {
                        if let Some(child) = guard.as_mut() {
                            let _ = child.kill();
                        }
                    }

                    let _ = events.send(RawProcessEvent::Cancelled);
                    return;
                }

                let exit_status = {
                    let mut guard = match child_for_thread.lock() {
                        Ok(guard) => guard,
                        Err(_) => return,
                    };

                    guard.as_mut().and_then(|child| child.try_wait().ok()).flatten()
                };

                if let Some(status) = exit_status {
                    let _ = events.send(RawProcessEvent::Exit {
                        code: status.code(),
                    });
                    return;
                }

                if !long_running_sent && started.elapsed() >= self.long_running_after {
                    long_running_sent = true;
                    let _ = events.send(RawProcessEvent::LongRunning {
                        elapsed_secs: started.elapsed().as_secs(),
                    });
                }

                if !timeout_sent && started.elapsed() >= self.timeout_after {
                    timeout_sent = true;
                    let _ = events.send(RawProcessEvent::TimedOut {
                        elapsed_secs: started.elapsed().as_secs(),
                    });
                }

                let (last_output_at, silent_for) = last_output
                    .lock()
                    .map(|instant| (*instant, instant.elapsed()))
                    .unwrap_or((started, Duration::default()));

                if silent_for >= self.no_activity_after
                    && last_reported_silence_for != Some(last_output_at)
                {
                    last_reported_silence_for = Some(last_output_at);
                    let _ = events.send(RawProcessEvent::Silent {
                        silent_secs: silent_for.as_secs(),
                    });
                }

                thread::sleep(POLL_INTERVAL);
            }
        });

        ProcessHandle {
            child: child_slot,
            cancel,
        }
    }
}

fn spawn_reader<R>(
    reader: R,
    stream: StreamKind,
    events: Sender<RawProcessEvent>,
    last_output: Arc<Mutex<Instant>>,
) where
    R: std::io::Read + Send + 'static,
{
    thread::spawn(move || {
        let reader = BufReader::new(reader);

        for line in reader.lines().map_while(Result::ok) {
            if let Ok(mut last_output) = last_output.lock() {
                *last_output = Instant::now();
            }

            let _ = events.send(RawProcessEvent::Output {
                stream: stream.clone(),
                line,
            });
        }
    });
}
