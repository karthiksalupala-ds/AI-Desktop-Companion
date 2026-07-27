use std::fmt::Debug;
use std::future::Future;
use std::pin::Pin;

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LlmDecision {
    #[serde(rename = "shouldSpeak")]
    pub should_speak: bool,
    pub emotion: String,
    pub intent: String,
    pub speech: String,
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
    ) -> Pin<Box<dyn Future<Output = Result<LlmDecision, String>> + Send + 'a>>;
}
