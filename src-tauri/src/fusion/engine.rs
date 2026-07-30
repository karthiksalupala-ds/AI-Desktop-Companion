use std::sync::mpsc::{Receiver, Sender};
use std::thread;
use crate::observation::raw::{RawObservation, obs_kind_label, obs_summary};
use crate::context::{ContextAggregator, WorldState, ContextSignal};
use crate::telemetry::{DevBus, AdkEvent};

pub enum FusionUpdate {
    /// A digested snapshot of the world state, pushed whenever it significantly changes
    Snapshot(WorldState),
    /// High-level signals extracted from raw observations
    Signals(Vec<ContextSignal>),
    /// Passthrough of un-interpretable raw events that Brain still needs for memory syncing
    Raw(RawObservation),
}

pub struct ContextFusionEngine {
    obs_rx: Receiver<RawObservation>,
    brain_tx: Sender<FusionUpdate>,
    aggregator: ContextAggregator,
    adk: DevBus,
}

impl ContextFusionEngine {
    pub fn new(obs_rx: Receiver<RawObservation>, brain_tx: Sender<FusionUpdate>, adk: DevBus) -> Self {
        Self {
            obs_rx,
            brain_tx,
            aggregator: ContextAggregator::new(),
            adk,
        }
    }

    pub fn start(mut self) {
        thread::Builder::new()
            .name("fusion-engine".to_string())
            .spawn(move || {
                while let Ok(obs) = self.obs_rx.recv() {
                    let ts = chrono::Local::now().format("[%H:%M:%S]").to_string();
                    if !matches!(obs, RawObservation::CpuUsage { .. }) {
                        println!("\n{} Observation: {:?}", ts, obs);
                    }

                    // Emit raw observation telemetry
                    self.adk.emit(AdkEvent::ObservationIngested {
                        kind:    obs_kind_label(&obs).to_string(),
                        summary: obs_summary(&obs),
                    });

                    // ADK: System metrics passthrough
                    match &obs {
                        RawObservation::CpuUsage { percent } => {
                            self.adk.emit(AdkEvent::SystemMetrics {
                                cpu_percent: *percent,
                                ram_mb:      self.aggregator.world_state.used_memory_mb,
                            });
                        }
                        RawObservation::MemoryPressure { used_mb, .. } => {
                            self.adk.emit(AdkEvent::SystemMetrics {
                                cpu_percent: self.aggregator.world_state.cpu_percent,
                                ram_mb:      *used_mb,
                            });
                        }
                        RawObservation::IdeEvent { payload } => {
                            match payload.r#type.as_str() {
                                "ide_connected" => self.adk.emit(AdkEvent::IdeConnected),
                                "ide_disconnected" => self.adk.emit(AdkEvent::IdeDisconnected { reason: "WebSocket closed".to_string() }),
                                _ => self.adk.emit(AdkEvent::IdeEventReceived {
                                    event_type: payload.r#type.clone(),
                                    file: payload.file.clone(),
                                    line: payload.line,
                                }),
                            }
                        }
                        _ => {}
                    }

                    // Ingest into Aggregator (Fusion)
                    let signals = self.aggregator.ingest(&obs);
                    
                    // Send to brain
                    let _ = self.brain_tx.send(FusionUpdate::Snapshot(self.aggregator.world_state.clone()));
                    
                    if !signals.is_empty() {
                        let _ = self.brain_tx.send(FusionUpdate::Signals(signals));
                    }

                    // Also pass through the raw observation because the Brain needs it for session memory (sync_session)
                    let _ = self.brain_tx.send(FusionUpdate::Raw(obs));
                }
            })
            .expect("failed to spawn fusion engine thread");
    }
}
