use crate::{
    animation::registry::AnimationRegistry,
    behavior::{registry::BehaviorRegistry, BehaviorKind},
    context::{ContextAggregator, ContextSignal, WorldState},
    decision::{DecisionEngine, WorldInput},
    emotion::EmotionEngine,
    llm::{prompt::PromptBuilder, AiOrchestrator},
    memory::MemoryBank,
    needs::NeedsEngine,
    observation::raw::RawObservation,
    personality::PersonalityProfile,
    speech::SpeechEngine,
    telemetry::{AdkEvent, BehaviorScore, DevBus, NeedsAdkSnapshot, WorldStateSnapshot},
};
use serde::Serialize;
use std::{
    sync::{mpsc::Receiver, Arc, Mutex},
    time::{Duration, Instant},
};
use tauri::{AppHandle, Emitter, Manager};

// ── Tauri events emitted to the frontend ────────────────────────────────────

#[derive(Debug, Clone, Serialize)]
pub struct BrainActionEvent {
    pub animation: String,
    pub thought: Option<String>,
    pub behavior: String,
    pub mood: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct BrainStateEvent {
    pub mood: String,
    pub intensity: f32,
    pub needs: crate::needs::NeedsSnapshot,
}

fn calculate_target_x(app: &AppHandle, win_x: i32, win_w: i32) -> i32 {
    let mut logical_target_x = win_x;
    
    if let Some(window) = app.get_webview_window("main") {
        if let Ok(Some(monitor)) = window.current_monitor() {
            let scale_factor = window.scale_factor().unwrap_or(1.0);
            let screen_w = monitor.size().width as i32;
            let pet_w = window.outer_size().unwrap_or(tauri::PhysicalSize { width: 360, height: 240 }).width as i32;
            let margin = (40.0 * scale_factor).round() as i32;

            println!("[NAV-DEBUG] Active window bounds: x={}, width={}", win_x, win_w);
            println!("[NAV-DEBUG] Pet window size: width={}", pet_w);

            let space_left = win_x;
            let space_right = screen_w - (win_x + win_w);
            
            let mut desired_side = "";
            let mut raw_target_x = 0;

            if win_w > screen_w - 150 {
                desired_side = "RIGHT (Maximized)";
                raw_target_x = screen_w - pet_w - margin;
            } else if space_right >= space_left && space_right >= pet_w {
                desired_side = "RIGHT";
                // pet is to the right of the active window. Stop at Edge's right + margin
                raw_target_x = win_x + win_w + margin;
            } else {
                desired_side = "LEFT";
                // pet is to the left of the active window. Stop at Edge's left - petWidth - margin
                raw_target_x = win_x - pet_w - margin;
            }

            println!("[NAV-DEBUG] Desired side: {}", desired_side);
            println!("[NAV-DEBUG] Raw target X: {}", raw_target_x);

            let clamped_target_x = raw_target_x.clamp(margin, (screen_w - pet_w - margin).max(margin));
            println!("[NAV-DEBUG] Clamped target X: {}", clamped_target_x);
            println!("[NAV-DEBUG] Final physical target X: {}", clamped_target_x);

            logical_target_x = (clamped_target_x as f64 / scale_factor).round() as i32;
            println!("[NAV-DEBUG] Final logical target X: {}", logical_target_x);
        }
    }
    
    logical_target_x
}

// ── Brain Coordinator ────────────────────────────────────────────────────────

/// The autonomous brain. Wakes on observations or slow-tick timer.
/// Owns all subsystems. Single-threaded — no shared state needed.
pub struct BrainCoordinator {
    app: AppHandle,
    fusion_rx: Receiver<crate::fusion::FusionUpdate>,
    obs_tx: std::sync::mpsc::Sender<RawObservation>,
    world_state: WorldState,
    memory: MemoryBank,
    emotion: EmotionEngine,
    needs: NeedsEngine,
    personality: PersonalityProfile,
    animation: AnimationRegistry,
    speech: SpeechEngine,
    slow_tick_dur: Duration,
    last_slow_tick: Instant,
    startup_greeted: bool,
    orchestrator: Option<Arc<AiOrchestrator>>,
    // ADK: Developer event bus — additive field, zero overhead when unused
    adk: DevBus,
    pending_user_query: Arc<Mutex<Option<String>>>,
    pending_critical_event: Arc<Mutex<Option<String>>>,
    last_behavior_time: Option<Instant>,
}

impl BrainCoordinator {
    pub fn new(
        app: AppHandle,
        fusion_rx: Receiver<crate::fusion::FusionUpdate>,
        obs_tx: std::sync::mpsc::Sender<RawObservation>,
        speech: SpeechEngine,
        personality: PersonalityProfile,
        orchestrator: Option<Arc<AiOrchestrator>>,
        adk: DevBus, // ADK: additive parameter
        pending_user_query: Arc<Mutex<Option<String>>>,
        pending_critical_event: Arc<Mutex<Option<String>>>,
    ) -> Self {
        Self {
            app,
            fusion_rx,
            obs_tx,
            world_state: WorldState::new(),
            memory: MemoryBank::new(),
            emotion: EmotionEngine::new(),
            needs: NeedsEngine::new(),
            personality,
            animation: AnimationRegistry::new(),
            speech,
            slow_tick_dur: Duration::from_secs(15), // quick first tick
            last_slow_tick: Instant::now(),
            startup_greeted: false,
            orchestrator,
            adk,
            pending_user_query,
            pending_critical_event,
            last_behavior_time: None,
        }
    }

    /// Main loop — runs on a dedicated thread. Never returns during normal operation.
    pub fn run(mut self) {
        loop {
            let elapsed = self.last_slow_tick.elapsed();
            let remaining = self.slow_tick_dur.saturating_sub(elapsed);

            match self.fusion_rx.recv_timeout(remaining) {
                Ok(update) => {
                    match update {
                        crate::fusion::FusionUpdate::Snapshot(ws) => {
                            self.world_state = ws;
                            // ADK: Emit WorldState snapshot
                            self.emit_world_state_snapshot();
                        }
                        crate::fusion::FusionUpdate::Signals(signals) => {
                            // Each significant signal updates emotion and may trigger a brain tick
                            for signal in &signals {
                                println!(
                                    "{} Context: {:?}",
                                    chrono::Local::now().format("[%H:%M:%S]"),
                                    signal
                                );

                                // ADK: Signal emitted
                                self.adk.emit(AdkEvent::SignalEmitted {
                                    signal: format!("{:?}", signal),
                                    confidence: 1.0, // signals that reach here already passed 0.60 gate
                                });

                                let prev_mood = self.emotion.state().mood.label().to_string();
                                self.emotion.process_signal(signal);
                                let new_state = self.emotion.state();

                                // ADK: Emotion changed if mood shifted
                                if new_state.mood.label() != prev_mood {
                                    self.adk.emit(AdkEvent::EmotionChanged {
                                        mood: new_state.mood.label().to_string(),
                                        intensity: new_state.intensity,
                                        valence: new_state.valence,
                                        trigger: format!("{:?}", signal),
                                    });
                                }

                                let t0 = Instant::now();
                                self.execute_brain_tick("observation");
                                let _ = t0; // duration logged inside execute_brain_tick
                            }
                        }
                        crate::fusion::FusionUpdate::Raw(obs) => {
                            // Update session memory from raw observation
                            self.sync_session(&obs);

                            // Autonomous Navigation decoupled from LLM
                            if let RawObservation::ActiveWindowChanged { app_name, window_x, window_width, .. } = &obs {
                                self.evaluate_autonomous_navigation(app_name, *window_x, *window_width);
                            }
                        }
                    }
                }

                Err(std::sync::mpsc::RecvTimeoutError::Timeout) => {
                    // Internal Brain state update only. Never dispatches behavior.
                    self.emotion.drift();
                    self.last_slow_tick = Instant::now();
                    self.slow_tick_dur = Duration::from_secs(20);
                }

                Err(std::sync::mpsc::RecvTimeoutError::Disconnected) => break,
            }

            // Needs update (influences scores but does not trigger autonomous actions)
            self.needs.tick();

            // ADK: Needs snapshot (after tick)
            let snap = self.needs.snapshot();
            self.adk.emit(AdkEvent::NeedsUpdate {
                needs: NeedsAdkSnapshot {
                    rest: snap.rest,
                    attention: snap.attention,
                    curiosity: snap.curiosity,
                    activity: snap.activity,
                    social: snap.social,
                    energy: snap.energy,
                },
            });
            // (Removed urgent needs autonomous trigger)
        }
    }

    // ── Core brain tick ─────────────────────────────────────────────────────
    // Priority Tiers:
    // Tier 0: User direct command — always wins immediately.
    // Tier 1: Critical events (build failed, crash, error) — wins unless Tier 0 is pending.
    // Tier 2+: Existing score-based ambient behaviors — unchanged.

    fn execute_brain_tick(&mut self, tick_type: &str) {
        let t0 = Instant::now();

        // Startup greeting (only once per session)
        if !self.startup_greeted && !self.memory.session.greeted_today {
            self.startup_greeted = true;
            self.dispatch_behavior(BehaviorKind::Greet);
            let dur = t0.elapsed().as_secs_f64() * 1000.0;
            self.adk.emit(AdkEvent::BrainTick {
                tick_type: tick_type.to_string(),
                duration_ms: dur,
            });
            return;
        }

        // Decide behavior (Overrides first, then score-based)
        let mut override_decision = None;
        if let Ok(mut pending) = self.pending_user_query.lock() {
            if let Some(query) = pending.take() {
                // Manually inject query into context so LLM responds to it
                self.memory.session.add_message("User", &query);
                override_decision = Some(crate::decision::DecisionResult {
                    behavior: BehaviorKind::ConversationalReply,
                    weight: f32::MAX, // Sentinel value for deterministic override
                    explanation: format!("Overridden by explicit user query: {}", query),
                });
            }
        }

        if override_decision.is_none() {
            if let Ok(mut pending) = self.pending_critical_event.lock() {
                if let Some(event) = pending.take() {
                    override_decision = Some(crate::decision::DecisionResult {
                        behavior: BehaviorKind::ExplainError,
                        weight: f32::MAX, // Sentinel value for deterministic override
                        explanation: format!("Overridden by critical event: {}", event),
                    });
                }
            }
        }

        // Global cooldown & anti-spam
        if override_decision.is_none() {
            if let Some(last_time) = self.last_behavior_time {
                if last_time.elapsed() < Duration::from_secs(15) {
                    // 15 seconds global cooldown
                    return;
                }
            }
        }

        // Assemble world model
        let world = WorldInput {
            context: &self.world_state,
            emotion: self.emotion.state(),
            memory: &self.memory,
            needs: &self.needs,
            personality: &self.personality,
        };

        // ADK: Pre-score all behaviors for explainability (only when dashboard connected)
        let adk_all_scores = if self.adk.receiver_count() > 0 {
            let world_adk = WorldInput {
                context: &self.world_state,
                emotion: self.emotion.state(),
                memory: &self.memory,
                needs: &self.needs,
                personality: &self.personality,
            };
            Some(
                BehaviorKind::all()
                    .iter()
                    .map(|&b| BehaviorScore {
                        behavior: b.label().to_string(),
                        score: crate::decision::scorer::score(b, &world_adk),
                    })
                    .collect::<Vec<_>>(),
            )
        } else {
            None
        };

        let result_opt = override_decision.or_else(|| DecisionEngine::decide(world));

        if let Some(result) = result_opt {
            let ts = chrono::Local::now().format("[%H:%M:%S]").to_string();
            println!("{} Decision: {:?}", ts, result.behavior);
            println!("{} {}", ts, result.explanation);

            // ADK: Brain decision event
            if let Some(mut scores) = adk_all_scores {
                scores.sort_by(|a, b| {
                    b.score
                        .partial_cmp(&a.score)
                        .unwrap_or(std::cmp::Ordering::Equal)
                });
                let winner_score = result.weight;
                let second_score = scores.get(1).map(|s| s.score).unwrap_or(0.01);

                let is_override = winner_score == f32::MAX;
                let confidence = if is_override {
                    1.0
                } else {
                    winner_score / (winner_score + second_score).max(0.001)
                };

                let rejected_top3: Vec<BehaviorScore> =
                    scores.iter().skip(1).take(3).cloned().collect();

                let needs_llm = matches!(
                    result.behavior,
                    BehaviorKind::ConversationalReply
                        | BehaviorKind::ExplainError
                        | BehaviorKind::CommentOnActivity
                        | BehaviorKind::SuggestCode
                        | BehaviorKind::Greet
                        | BehaviorKind::CheckIn
                        | BehaviorKind::Encourage
                        | BehaviorKind::Comfort
                        | BehaviorKind::Celebrate
                        | BehaviorKind::Warn
                );

                self.adk.emit(AdkEvent::BrainDecision {
                    all_scores: scores,
                    winner: result.behavior.label().to_string(),
                    winner_score,
                    rejected_top3,
                    confidence,
                    is_override,
                    needs_llm,
                    needs_voice: needs_llm, // voice follows LLM in current impl
                    needs_anim: true,       // animation always runs
                });
            }

            // Execute behavior
            self.dispatch_behavior(result.behavior);
            self.last_behavior_time = Some(Instant::now());
        } else {
            // Should I react? gate returned None
            println!(
                "{} Brain: Decision below threshold, remaining silent.",
                chrono::Local::now().format("[%H:%M:%S]")
            );
        }

        let duration_ms = t0.elapsed().as_secs_f64() * 1000.0;
        self.adk.emit(AdkEvent::BrainTick {
            tick_type: tick_type.to_string(),
            duration_ms,
        });
    }

    fn dispatch_behavior(&mut self, behavior: BehaviorKind) {
        let result = BehaviorRegistry::execute(behavior);
        let ts = chrono::Local::now().format("[%H:%M:%S]").to_string();
        println!("{} Behavior: {:?}", ts, behavior.label());

        let mut used_llm = false;

        let uses_llm = matches!(
            behavior,
            BehaviorKind::ConversationalReply
                | BehaviorKind::ExplainError
                | BehaviorKind::CommentOnActivity
                | BehaviorKind::SuggestCode
                | BehaviorKind::Greet
                | BehaviorKind::CheckIn
                | BehaviorKind::Encourage
                | BehaviorKind::Comfort
                | BehaviorKind::Celebrate
                | BehaviorKind::Warn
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
                    &self.world_state,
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
                let adk = self.adk.clone(); // ADK: clone bus for callback thread
                let llm_t0 = Instant::now();

                let win_x = self.world_state.active_window_x;
                let win_y = self.world_state.active_window_y;
                let win_w = self.world_state.active_window_width;
                let win_h = self.world_state.active_window_height;
                
                // ADK: LLM requested
                self.adk.emit(AdkEvent::LlmRequested {
                    behavior: behavior.label().to_string(),
                    task_hint: task.chars().take(120).collect(),
                    prompt_chars: prompt.context.len() + prompt.task.len(),
                });

                println!(
                    "{} LLM: Requesting generation via Orchestrator...",
                    chrono::Local::now().format("[%H:%M:%S]")
                );
                let requested = orch.request_llm(prompt, move |res| {
                    let ts = chrono::Local::now().format("[%H:%M:%S]").to_string();
                    let latency_ms = llm_t0.elapsed().as_millis() as u64;

                    match res {
                        Ok(decision) => {
                            println!("{} LLM Decision: {:?}", ts, decision);

                            // ADK: LLM response
                            adk.emit(AdkEvent::LlmResponse {
                                behavior: behavior_label.clone(),
                                latency_ms,
                                speech: decision.speech.clone(),
                                intent: decision.intent.clone(),
                                emotion: decision.emotion.clone(),
                                should_speak: decision.should_speak,
                            });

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

                            // ADK: Animation selected
                            adk.emit(AdkEvent::AnimationSelected {
                                behavior: mapped_behavior.label().to_string(),
                                animation: final_animation.clone(),
                                pool_size: 0, // registry doesn't expose pool size externally
                            });

                            let action = BrainActionEvent {
                                animation: final_animation,
                                thought: Some(decision.speech.clone()),
                                behavior: behavior_label.clone(),
                                mood: decision.emotion,
                            };

                            // Autonomous Navigation: navigate to window if contextual
                            let is_contextual = matches!(
                                behavior,
                                BehaviorKind::ExplainError
                                    | BehaviorKind::CommentOnActivity
                                    | BehaviorKind::SuggestCode
                            );

                            println!("[NAV-DEBUG] Selected behavior: {:?}", behavior);
                            println!("[NAV-DEBUG] Active window requires navigation: {}", is_contextual);
                            
                            if !is_contextual {
                                println!("[NAV-DEBUG] Navigation reason: Behavior {:?} is not contextual", behavior);
                            } else if win_w <= 0 {
                                println!("[NAV-DEBUG] Navigation reason: Window width is invalid ({})", win_w);
                            } else {
                                println!("[NAV-DEBUG] Navigation reason: Contextual behavior and valid window");
                            }

                            if is_contextual && win_w > 0 {
                                let target_x = calculate_target_x(&app, win_x, win_w);
                                
                                println!("{} 🚶 [Navigation] Target window: {}, Target X: {}", ts, win_w, target_x);
                                
                                #[derive(serde::Serialize, Clone)]
                                #[serde(rename_all = "camelCase")]
                                struct NavigatePayload {
                                    target_x: i32,
                                    target_y: i32,
                                    behavior: String,
                                }
                                
                                let _ = app.emit("navigate-to-window", NavigatePayload {
                                    target_x,
                                    target_y: win_y,
                                    behavior: behavior_label.clone(),
                                });
                                println!("[NAV-DEBUG] Navigation event emitted: true");
                            } else {
                                println!("[NAV-DEBUG] Navigation event emitted: false");
                            }

                            let _ = app.emit("brain-action", &action);

                            if decision.should_speak {
                                println!("{} Voice: Spoken via LLM", ts);
                                let _ = obs_tx.send(RawObservation::AiMessage {
                                    text: decision.speech.clone(),
                                });
                                voice.speak(decision.speech);
                            }
                        }
                        Err(e) => {
                            eprintln!("{} LLM Error: {}", ts, e);

                            // ADK: LLM error
                            adk.emit(AdkEvent::LlmError {
                                behavior: behavior_label.clone(),
                                error: e.clone(),
                            });

                            let _ = obs_tx.send(RawObservation::AiMessage {
                                text: "I'm having trouble thinking right now.".to_string(),
                            });
                            voice.speak("I'm having trouble thinking right now.");

                            // Fallback animation
                            let final_animation = animation_registry.select(behavior);
                            let action = BrainActionEvent {
                                animation: final_animation,
                                thought: Some("I'm having trouble thinking right now.".to_string()),
                                behavior: behavior_label.clone(),
                                mood: current_mood,
                            };

                            let is_contextual = matches!(
                                behavior,
                                BehaviorKind::ExplainError
                                    | BehaviorKind::CommentOnActivity
                                    | BehaviorKind::SuggestCode
                            );

                            println!("[NAV-DEBUG] Selected behavior: {:?}", behavior);
                            println!("[NAV-DEBUG] Active window requires navigation: {}", is_contextual);
                            
                            if !is_contextual {
                                println!("[NAV-DEBUG] Navigation reason: Behavior {:?} is not contextual", behavior);
                            } else if win_w <= 0 {
                                println!("[NAV-DEBUG] Navigation reason: Window width is invalid ({})", win_w);
                            } else {
                                println!("[NAV-DEBUG] Navigation reason: Contextual behavior and valid window");
                            }

                            if is_contextual && win_w > 0 {
                                let target_x = calculate_target_x(&app, win_x, win_w);
                                
                                println!("{} 🚶 [Navigation] Target window (error fallback): {}, Target X: {}", ts, win_w, target_x);
                                
                                #[derive(serde::Serialize, Clone)]
                                #[serde(rename_all = "camelCase")]
                                struct NavigatePayload {
                                    target_x: i32,
                                    target_y: i32,
                                    behavior: String,
                                }
                                
                                let _ = app.emit("navigate-to-window", NavigatePayload {
                                    target_x,
                                    target_y: win_y,
                                    behavior: behavior_label.clone(),
                                });
                                println!("[NAV-DEBUG] Navigation event emitted: true");
                            } else {
                                println!("[NAV-DEBUG] Navigation event emitted: false");
                            }

                            let _ = app.emit("brain-action", &action);
                        }
                    }
                });

                if requested {
                    used_llm = true;
                    // Immediately emit a "Thinking" animation while waiting
                    let think_anim = self.animation.select(BehaviorKind::Think);

                    // ADK: Thinking animation while LLM is pending
                    self.adk.emit(AdkEvent::AnimationSelected {
                        behavior: BehaviorKind::Think.label().to_string(),
                        animation: think_anim.clone(),
                        pool_size: 0,
                    });

                    let action = BrainActionEvent {
                        animation: think_anim,
                        thought: Some("...".to_string()),
                        behavior: behavior.label().to_string(),
                        mood: self.emotion.state().mood.label().to_string(),
                    };
                    let _ = self.app.emit("brain-action", &action);
                } else {
                    println!(
                        "{} LLM: Skipped (Orchestrator busy)",
                        chrono::Local::now().format("[%H:%M:%S]")
                    );
                    // ADK: LLM skipped — orchestrator busy
                    self.adk.emit(AdkEvent::LlmSkipped {
                        behavior: behavior.label().to_string(),
                        reason: "orchestrator_busy".to_string(),
                    });
                }
            } else {
                println!(
                    "{} LLM: Skipped (Orchestrator is None - Missing API Key?)",
                    chrono::Local::now().format("[%H:%M:%S]")
                );
                // ADK: LLM skipped — no API key
                self.adk.emit(AdkEvent::LlmSkipped {
                    behavior: behavior.label().to_string(),
                    reason: "no_api_key".to_string(),
                });
            }
        } else {
            println!(
                "{} LLM: Skipped (Behavior does not use LLM)",
                chrono::Local::now().format("[%H:%M:%S]")
            );
            // ADK: LLM skipped — behavior doesn't need LLM
            self.adk.emit(AdkEvent::LlmSkipped {
                behavior: behavior.label().to_string(),
                reason: "behavior_no_llm".to_string(),
            });
        }

        // Fallback for non-LLM behaviors, or if orchestrator was busy/missing
        if !used_llm {
            let animation_id = self.animation.select(behavior);

            // ADK: Animation selected (non-LLM path)
            self.adk.emit(AdkEvent::AnimationSelected {
                behavior: behavior.label().to_string(),
                animation: animation_id.clone(),
                pool_size: 0,
            });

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

        // ADK: Memory recorded
        self.adk.emit(AdkEvent::MemoryRecorded {
            tag: behavior.memory_tag().to_string(),
            short_term_count: self.memory.short.count_recent(behavior.memory_tag()),
            session_greeted: self.memory.session.greeted_today,
            session_celebrated: self.memory.session.celebrated_this_build,
        });

        // Handle session memory tags
        if let Some(tag) = result.memory_tag {
            match tag {
                "greeted" => self.memory.session.mark_greeted(),
                "celebrated_build" => {
                    let id = {
                        let agg = self.aggregator.lock().unwrap();
                        agg.world_state.current_build_id
                    };
                    self.memory.session.mark_celebrated(id);
                },
                "comforted" => self.memory.session.mark_comforted(),
                _ => {}
            }
        }

        // Replenish needs satisfied by this behavior
        self.needs.replenish_for_behavior(behavior);

        let state = BrainStateEvent {
            mood: self.emotion.state().mood.label().to_string(),
            intensity: self.emotion.state().intensity,
            needs: self.needs.snapshot(),
        };
        let _ = self.app.emit("brain-state-update", &state);
    }

    // ── ADK helpers ──────────────────────────────────────────────────────────

    fn emit_world_state_snapshot(&self) {
        if self.adk.receiver_count() == 0 {
            return;
        }
        let ws = &self.world_state;
        self.adk.emit(AdkEvent::WorldStateUpdate {
            snapshot: WorldStateSnapshot {
                active_app: ws.active_app.clone(),
                active_window_title: ws.active_window_title.clone(),
                idle_secs: ws.idle_secs,
                cpu_percent: ws.cpu_percent,
                used_memory_mb: ws.used_memory_mb,
                is_coding: ws.is_coding,
                is_browsing: ws.is_browsing,
                is_terminal: ws.is_terminal,
                active_ide_file: ws.active_ide_file.clone(),
                cursor_line: ws.active_ide_cursor_line,
                error_count: ws.active_ide_diagnostics_error_count,
                warning_count: ws.active_ide_diagnostics_warning_count,
                active_signals: ws
                    .active_signals
                    .iter()
                    .map(|s| format!("{:?}", s))
                    .collect(),
            },
        });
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

    fn evaluate_autonomous_navigation(&self, app_name: &str, win_x: i32, win_w: i32) {
        let app_lower = app_name.to_lowercase();
        let is_contextual = app_lower.contains("msedge") 
            || app_lower.contains("chrome") 
            || app_lower.contains("firefox") 
            || app_lower.contains("safari") 
            || app_lower.contains("brave")
            || app_lower.contains("code") 
            || app_lower.contains("idea") 
            || app_lower.contains("ide") 
            || app_lower.contains("rustrover") 
            || app_lower.contains("cursor");

        println!("[NAV-DEBUG] ActiveWindowChanged");
        println!("[NAV-DEBUG] app={}", app_name);
        println!("[NAV-DEBUG] navigation_required={}", is_contextual);

        if !is_contextual {
            println!("[NAV-DEBUG] reason=App is not a browser or IDE");
        } else if win_w <= 0 {
            println!("[NAV-DEBUG] reason=Invalid window width");
        } else {
            println!("[NAV-DEBUG] reason=Contextual application detected");
            
            // calculate_target_x now returns the logical target X directly
            let logical_target_x = calculate_target_x(&self.app, win_x, win_w);
            
            println!("[NAV-DEBUG] targetX={}", logical_target_x);
            println!("[NAV-DEBUG] targetY={}", 0);
            
            #[derive(serde::Serialize, Clone)]
            #[serde(rename_all = "camelCase")]
            struct NavigatePayload {
                target_x: i32,
                target_y: i32,
                behavior: String,
            }
            
            let _ = self.app.emit("navigate-to-window", NavigatePayload {
                target_x: logical_target_x,
                target_y: 0,
                behavior: "AutonomousNavigation".to_string(),
            });
            println!("[NAV-DEBUG] navigate-to-window emitted=true");
        }
    }
}
