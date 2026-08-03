use std::collections::VecDeque;
use std::time::Instant;

const MAX_PHRASE_DEDUP: usize = 5;

#[derive(Debug, Clone, serde::Serialize)]
pub struct ChatMessage {
    pub role: String,
    pub content: String,
}

/// Tracks facts about the current work session.
pub struct SessionMemory {
    pub session_start:         Instant,
    pub build_count:           u32,
    pub error_count:           u32,
    pub last_build_succeeded:  bool,
    pub greeted_today:         bool,
    pub celebrated_this_build: bool,
    pub last_celebrated_build_id: Option<u64>,
    pub comforted_after_fail:  bool,
    pub consecutive_fails:     u32,
    pub recent_phrases:        VecDeque<String>,
    pub transcript:            VecDeque<ChatMessage>,
    pub task_state:            crate::memory::task::TaskState,
}

impl SessionMemory {
    pub fn new() -> Self {
        Self {
            session_start:         Instant::now(),
            build_count:           0,
            error_count:           0,
            last_build_succeeded:  false,
            greeted_today:         false,
            celebrated_this_build: false,
            last_celebrated_build_id: None,
            comforted_after_fail:  false,
            consecutive_fails:     0,
            recent_phrases:        VecDeque::with_capacity(MAX_PHRASE_DEDUP),
            transcript:            VecDeque::with_capacity(20),
            task_state:            crate::memory::task::TaskState::new(),
        }
    }

    pub fn session_hours(&self) -> f32 {
        self.session_start.elapsed().as_secs_f32() / 3600.0
    }

    pub fn record_phrase(&mut self, phrase: &str) {
        if self.recent_phrases.len() >= MAX_PHRASE_DEDUP {
            self.recent_phrases.pop_front();
        }
        self.recent_phrases.push_back(phrase.to_string());
    }

    pub fn was_recently_said(&self, phrase: &str) -> bool {
        self.recent_phrases.contains(&phrase.to_string())
    }

    pub fn add_message(&mut self, role: &str, content: &str) {
        if let Some(last) = self.transcript.back() {
            if last.role == role && last.content == content {
                return; // deduplicate
            }
        }
        self.transcript.push_back(ChatMessage {
            role: role.to_string(),
            content: content.to_string(),
        });
        if self.transcript.len() > 10 {
            self.transcript.pop_front();
        }
    }

    pub fn on_build_success(&mut self) {
        self.build_count += 1;
        self.last_build_succeeded = true;
        self.consecutive_fails = 0;
        self.celebrated_this_build = false;
        self.comforted_after_fail = false;
    }

    pub fn on_build_failure(&mut self) {
        self.error_count += 1;
        self.last_build_succeeded = false;
        self.consecutive_fails += 1;
        self.comforted_after_fail = false;
    }

    pub fn mark_greeted(&mut self) { self.greeted_today = true; }
    pub fn mark_celebrated(&mut self, build_id: u64) { 
        self.celebrated_this_build = true; 
        self.last_celebrated_build_id = Some(build_id);
    }
    pub fn mark_comforted(&mut self) { self.comforted_after_fail = true; }

    pub fn update_task_state(&mut self, update: crate::memory::task::TaskStateUpdate) {
        self.task_state.update(update);
    }
}
