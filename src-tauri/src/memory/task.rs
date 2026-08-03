use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TaskState {
    pub current_task: Option<String>,
    pub current_step: Option<String>,
    pub pending_action: Option<String>,
    pub recent_problem: Option<String>,
    pub active_context: Option<String>,
}

impl TaskState {
    pub fn new() -> Self {
        Self {
            current_task: None,
            current_step: None,
            pending_action: None,
            recent_problem: None,
            active_context: None,
        }
    }

    pub fn update(&mut self, update: TaskStateUpdate) {
        if let Some(task) = update.current_task {
            if !task.trim().is_empty() { self.current_task = Some(task); }
        }
        if let Some(step) = update.current_step {
            if !step.trim().is_empty() { self.current_step = Some(step); }
        }
        if let Some(action) = update.pending_action {
            if !action.trim().is_empty() { self.pending_action = Some(action); }
        }
        if let Some(problem) = update.recent_problem {
            if !problem.trim().is_empty() { self.recent_problem = Some(problem); }
        }
        if let Some(context) = update.active_context {
            if !context.trim().is_empty() { self.active_context = Some(context); }
        }
    }
}

/// The structure that the LLM will output when it wants to update the pet's working memory
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct TaskStateUpdate {
    #[serde(default)]
    pub current_task: Option<String>,
    #[serde(default)]
    pub current_step: Option<String>,
    #[serde(default)]
    pub pending_action: Option<String>,
    #[serde(default)]
    pub recent_problem: Option<String>,
    #[serde(default)]
    pub active_context: Option<String>,
}
