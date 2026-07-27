use crate::{
    animation::registry::AnimationRegistry,
    behavior::{registry::BehaviorRegistry, BehaviorKind},
    context::{ContextAggregator, ContextSignal},
    decision::{DecisionEngine, WorldInput},
    emotion::EmotionEngine,
    memory::MemoryBank,
    needs::NeedsEngine,
    observation::raw::RawObservation,
    personality::PersonalityProfile,
    speech::SpeechEngine,
    llm::{AiOrchestrator, prompt::PromptBuilder},
};
use serde::Serialize;
use std::{
    sync::{mpsc::Receiver, Arc},
    time::{Duration, Instant},
};
use tauri::{AppHandle, Emitter};

// ── Tauri events emitted to the frontend ────────────────────────────────────

#[derive(Debug, Clone, Serialize)]
pub struct BrainActionEvent {
    pub animation: String,
    pub thought:   Option<String>,
    pub behavior:  String,
    pub mood:      String,
}

#[derive(Debug, Clone, Serialize)]
pub struct BrainStateEvent {
    pub mood:      String,
    pub intensity: f32,
    pub needs:     crate::needs::NeedsSnapshot,
}

// ── Brain Coordinator ────────────────────────────────────────────────────────

/// The autonomous brain. Wakes on observations or slow-tick timer.
/// Owns all subsystems. Single-threaded — no shared state needed.
pub struct BrainCoordinator {
    app:            AppHandle,
    obs_rx:         Receiver<RawObservation>,
    obs_tx:         std::sync::mpsc::Sender<RawObservation>,
    aggregator:     ContextAggregator,
    memory:         MemoryBank,
    emotion:        EmotionEngine,
    needs:          NeedsEngine,
    personality:    PersonalityProfile,
    animation:      AnimationRegistry,
    speech:         SpeechEngine,
    slow_tick_dur:  Duration,
    last_slow_tick: Instant,
    startup_greeted: bool,
    orchestrator:   Option<Arc<AiOrchestrator>>,
}

impl BrainCoordinator {
    pub fn new(
        app:         AppHandle,
        obs_rx:      Receiver<RawObservation>,
        obs_tx:      std::sync::mpsc::Sender<RawObservation>,
        speech:      SpeechEngine,
        personality: PersonalityProfile,
        orchestrator: Option<Arc<AiOrchestrator>>,
    ) -> Self {
        Self {
            app,
            obs_rx,
            obs_tx,
            aggregator:      ContextAggregator::new(),
            memory:          MemoryBank::new(),
            emotion:         EmotionEngine::new(),
            needs:           NeedsEngine::new(),
            personality,
            animation:       AnimationRegistry::new(),
            speech,
            slow_tick_dur:   Duration::from_secs(15), // quick first tick
            last_slow_tick:  Instant::now(),
            startup_greeted: false,
            orchestrator,
        }
    }

    /// Main loop — runs on a dedicated thread. Never returns during normal operation.
    pub fn run(mut self) {
        loop {
            let elapsed = self.last_slow_tick.elapsed();
            let remaining = self.slow_tick_dur.saturating_sub(elapsed);

            match self.obs_rx.recv_timeout(remaining) {
                Ok(obs) => {
                    let ts = chrono::Local::now().format("[%H:%M:%S]").to_string();
                    if !matches!(obs, RawObservation::CpuUsage { .. }) {
                        println!("\n{} Observation: {:?}", ts, obs);
                    }

                    // Update session memory from raw observation
                    self.sync_session(&obs);

                    // Aggregator updates WorldState and extracts significant signals
                    let signals = self.aggregator.ingest(&obs);

                    // Each significant signal updates emotion and may trigger a brain tick
                    for signal in signals {
                        println!("{} Context: {:?}", chrono::Local::now().format("[%H:%M:%S]"), signal);
                        self.emotion.process_signal(&signal);
                        self.execute_brain_tick();
                    }
                }

                Err(std::sync::mpsc::RecvTimeoutError::Timeout) => {
                    // Slow-tick heartbeat
                    self.emotion.drift();
                    self.execute_brain_tick();
                    self.last_slow_tick = Instant::now();

                    // Jitter next tick: 2–5 minutes (feels natural, not robotic)
                    let jitter: u64 = 120 + (rand::random::<u64>() % 180);
                    self.slow_tick_dur = Duration::from_secs(jitter);
                }

                Err(std::sync::mpsc::RecvTimeoutError::Disconnected) => break,
            }

            // Check if any needs crossed their urgent threshold
            let urgent = self.needs.tick();
            for need_kind in urgent {
                // Only react if no observation-driven tick just happened
                self.execute_brain_tick();
                let _ = need_kind; // used conceptually, logged in future
            }
        }
    }

    // ── Core brain tick ─────────────────────────────────────────────────────

    fn execute_brain_tick(&mut self) {
        // Startup greeting (only once per session)
        if !self.startup_greeted && !self.memory.session.greeted_today {
            self.startup_greeted = true;
            self.dispatch_behavior(BehaviorKind::Greet);
            return;
        }

        // Assemble world model
        let world = WorldInput {
            context:     &self.aggregator.world_state,
            emotion:     self.emotion.state(),
            memory:      &self.memory,
            needs:       &self.needs,
            personality: &self.personality,
        };

        // Decide behavior
        let result = DecisionEngine::decide(world);
        let ts = chrono::Local::now().format("[%H:%M:%S]").to_string();
        println!("{} Decision: {:?}", ts, result.behavior);
        println!("{} Reason: Score = {:.2}", ts, result.weight);

        // Execute behavior
        self.dispatch_behavior(result.behavior);
    }

    fn dispatch_behavior(&mut self, behavior: BehaviorKind) {
        let result = BehaviorRegistry::execute(behavior);
        let ts = chrono::Local::now().format("[%H:%M:%S]").to_string();
        println!("{} Behavior: {:?}", ts, behavior.label());

        let mut used_llm = false;

        let uses_llm = matches!(
            behavior,
            BehaviorKind::ConversationalReply | BehaviorKind::ExplainError | BehaviorKind::CommentOnActivity
            | BehaviorKind::SuggestCode | BehaviorKind::Greet | BehaviorKind::CheckIn | BehaviorKind::Encourage 
            | BehaviorKind::Comfort | BehaviorKind::Celebrate | BehaviorKind::Warn
        );

        if uses_llm {
            if let Some(orch) = &self.orchestrator {
                let task = match behavior {
                    BehaviorKind::ExplainError => "Generate ONE natural conversational response under 30 words explaining the recent error. Do not repeat previous phrases.",
                    BehaviorKind::SuggestCode => "You are pairing with the user. Looking at the code snippet they just wrote, provide ONE short, insightful coding suggestion, best practice, or observation (under 20 words). Do not just restate what they wrote.",
                    BehaviorKind::CommentOnActivity => "Generate a short, friendly comment (under 15 words) about what the user is currently doing on their screen based on the context. Do not repeat previous phrases.",
                    BehaviorKind::Greet => "Generate a short, friendly greeting (under 15 words) to welcome the user.",
                    BehaviorKind::CheckIn => "Generate a short check-in message (under 15 words) to see how the user is doing.",
                    BehaviorKind::Encourage => "Generate a short, encouraging message (under 15 words) to keep the user motivated.",
                    BehaviorKind::Comfort => "Generate a short, comforting message (under 15 words) because something went wrong or the user is frustrated.",
                    BehaviorKind::Celebrate => "Generate a short celebratory message (under 15 words) for a success or build completion.",
                    BehaviorKind::Warn => "Generate a short warning message (under 15 words) about a potential issue.",
                    _ => "Generate ONE natural conversational response under 30 words. Do not repeat previous phrases.",
                };
                
                let prompt = PromptBuilder::build(
                    &self.aggregator.world_state,
                    &self.emotion.state(),
                    &self.memory,
                    &self.needs,
                    &self.personality,
                    task,
                );
                
                let voice = self.speech.voice().clone();
                let app = self.app.clone();
                let mut animation_registry = self.animation.clone();
                let current_mood = self.emotion.state().mood.label().to_string();
                let behavior_label = behavior.label().to_string();
                let obs_tx = self.obs_tx.clone();
                
                println!("{} LLM: Requesting generation via Orchestrator...", chrono::Local::now().format("[%H:%M:%S]"));
                let requested = orch.request_llm(prompt, move |res| {
                    let ts = chrono::Local::now().format("[%H:%M:%S]").to_string();
                    match res {
                        Ok(decision) => {
                            println!("{} LLM Decision: {:?}", ts, decision);
                            
                            // Map LLM Intent back to a BehaviorKind to select animation
                            let mapped_behavior = match decision.intent.as_str() {
                                "greet" => BehaviorKind::Greet,
                                "celebrate" => BehaviorKind::Celebrate,
                                "warn" => BehaviorKind::Warn,
                                "comfort" => BehaviorKind::Comfort,
                                "think" => BehaviorKind::Think,
                                "suggest" => BehaviorKind::SuggestCode,
                                "wait" => BehaviorKind::Wait,
                                "observe" => BehaviorKind::Observe,
                                "dance" => BehaviorKind::Dance,
                                _ => behavior,
                            };

                            let final_animation = animation_registry.select(mapped_behavior);

                            let action = BrainActionEvent {
                                animation: final_animation,
                                thought: Some(decision.speech.clone()),
                                behavior: behavior_label,
                                mood: decision.emotion,
                            };
                            let _ = app.emit("brain-action", &action);

                            if decision.should_speak {
                                println!("{} Voice: Spoken via LLM", ts);
                                let _ = obs_tx.send(RawObservation::AiMessage { text: decision.speech.clone() });
                                voice.speak(decision.speech);
                            }
                        }
                        Err(e) => {
                            eprintln!("{} LLM Error: {}", ts, e);
                            let _ = obs_tx.send(RawObservation::AiMessage { text: "I'm having trouble thinking right now.".to_string() });
                            voice.speak("I'm having trouble thinking right now.");
                            
                            // Fallback animation
                            let final_animation = animation_registry.select(behavior);
                            let action = BrainActionEvent {
                                animation: final_animation,
                                thought: Some("I'm having trouble thinking right now.".to_string()),
                                behavior: behavior_label,
                                mood: current_mood,
                            };
                            let _ = app.emit("brain-action", &action);
                        }
                    }
                });

                if requested {
                    used_llm = true;
                    // Immediately emit a "Thinking" animation while waiting
                    let action = BrainActionEvent {
                        animation: self.animation.select(BehaviorKind::Think),
                        thought: Some("...".to_string()),
                        behavior: behavior.label().to_string(),
                        mood: self.emotion.state().mood.label().to_string(),
                    };
                    let _ = self.app.emit("brain-action", &action);
                } else {
                    println!("{} LLM: Skipped (Orchestrator busy)", chrono::Local::now().format("[%H:%M:%S]"));
                }
            } else {
                println!("{} LLM: Skipped (Orchestrator is None - Missing API Key?)", chrono::Local::now().format("[%H:%M:%S]"));
            }
        } else {
            println!("{} LLM: Skipped (Behavior does not use LLM)", chrono::Local::now().format("[%H:%M:%S]"));
        }

        // Fallback for non-LLM behaviors, or if orchestrator was busy/missing
        if !used_llm {
            let animation_id = self.animation.select(behavior);
            
            let action = BrainActionEvent {
                animation: animation_id,
                thought: None, // No hardcoded fallback speech. Brain stays silent if no LLM.
                behavior: behavior.label().to_string(),
                mood: self.emotion.state().mood.label().to_string(),
            };
            let _ = self.app.emit("brain-action", &action);
        }

        // Write behavior to short-term memory (for recency penalty)
        self.memory.record(behavior.memory_tag(), "");

        // Handle session memory tags
        if let Some(tag) = result.memory_tag {
            match tag {
                "greeted"          => self.memory.session.mark_greeted(),
                "celebrated_build" => self.memory.session.mark_celebrated(),
                "comforted"        => self.memory.session.mark_comforted(),
                _ => {}
            }
        }

        // Replenish needs satisfied by this behavior
        self.needs.replenish_for_behavior(behavior);


        let state = BrainStateEvent {
            mood:      self.emotion.state().mood.label().to_string(),
            intensity: self.emotion.state().intensity,
            needs:     self.needs.snapshot(),
        };
        let _ = self.app.emit("brain-state-update", &state);
    }

    // ── Sync session memory from raw observations ────────────────────────────

    fn sync_session(&mut self, obs: &RawObservation) {
        match obs {
            RawObservation::ProcessExited { code: Some(0) } => {
                self.memory.session.on_build_success();
                self.needs.attention.restore(0.20);
            }
            RawObservation::ProcessExited { .. } => {
                self.memory.session.on_build_failure();
            }
            RawObservation::UserResumed => {
                self.needs.attention.restore(0.30);
                self.needs.social.restore(0.20);
            }
            RawObservation::UserIdleSeconds { secs } if *secs > 300 => {
                // Social need drains during user absence
                self.needs.social.decay(0.05);
            }
            RawObservation::UserMessage { text } => {
                self.memory.session.add_message("User", text);
            }
            RawObservation::AiMessage { text } => {
                self.memory.session.add_message("Pet", text);
            }
            _ => {}
        }
    }
}
