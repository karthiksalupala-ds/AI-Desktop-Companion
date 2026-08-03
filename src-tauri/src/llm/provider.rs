use std::fmt::Debug;
use std::future::Future;
use std::pin::Pin;

use serde::{Deserialize, Serialize};

use crate::memory::task::TaskStateUpdate;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JarvisAction {
    pub action: String, // "SPEAK", "ASK", "ACT", "USE_TOOL", "WAIT", "NAVIGATE"
    pub speech: Option<String>,
    pub tool_name: Option<String>,
    pub tool_args: Option<serde_json::Value>,
    pub memory_update: Option<TaskStateUpdate>,
    pub emotion: String,
    pub intent: String,
    pub reason: String,
}

#[derive(Debug, Clone)]
pub struct StructuredPrompt {
    pub context: String,
    pub task: String,
}

pub trait LlmProvider: Send + Sync {
    /// Submits a structured prompt and returns a structured LLM decision
    fn generate_response<'a>(
        &'a self,
        prompt: &'a StructuredPrompt,
    ) -> Pin<Box<dyn Future<Output = Result<JarvisAction, String>> + Send + 'a>>;
}
