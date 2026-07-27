use crate::llm::provider::{LlmProvider, StructuredPrompt, LlmDecision};
use std::sync::Arc;
use tokio::runtime::Runtime;
use tokio::sync::mpsc;

type Job = (StructuredPrompt, Box<dyn FnOnce(Result<LlmDecision, String>) + Send + 'static>);

pub struct AiOrchestrator {
    runtime: Runtime,
    tx: mpsc::UnboundedSender<Job>,
}

impl AiOrchestrator {
    pub fn new(provider: Arc<dyn LlmProvider>) -> Option<Self> {
        let runtime = Runtime::new().ok()?;
        
        let (tx, mut rx) = mpsc::unbounded_channel::<Job>();
        
        // Background loop that executes jobs sequentially
        runtime.spawn(async move {
            while let Some((prompt, on_complete)) = rx.recv().await {
                let res = provider.generate_response(&prompt).await;
                on_complete(res);
            }
        });
        
        Some(Self {
            runtime,
            tx,
        })
    }

    /// Spawns a background request to the LLM by pushing it to a queue.
    /// Returns true always since it never drops requests.
    pub fn request_llm<F>(&self, prompt: StructuredPrompt, on_complete: F) -> bool 
    where 
        F: FnOnce(Result<LlmDecision, String>) + Send + 'static,
    {
        let _ = self.tx.send((prompt, Box::new(on_complete)));
        true
    }
}

