use reqwest::Client;
use serde_json::json;
use std::env;
use std::future::Future;
use std::pin::Pin;

pub struct OpenRouterProvider {
    client: Client,
    api_key: String,
    model: String,
}

impl OpenRouterProvider {
    pub fn new(model: &str) -> Option<Self> {
        let api_key = env::var("OPENROUTER_API_KEY").ok()?;
        Some(Self {
            client: Client::new(),
            api_key,
            model: model.to_string(),
        })
    }
}
use crate::llm::provider::{LlmProvider, StructuredPrompt, JarvisAction};

impl LlmProvider for OpenRouterProvider {
    fn generate_response<'a>(
        &'a self,
        prompt: &'a StructuredPrompt,
    ) -> Pin<Box<dyn Future<Output = Result<JarvisAction, String>> + Send + 'a>> {
        let system = format!("{}\n\nTask: {}", prompt.context, prompt.task);
        
        let req = self.client
            .post("https://openrouter.ai/api/v1/chat/completions")
            .header("Authorization", format!("Bearer {}", self.api_key))
            .json(&json!({
                "model": self.model,
                "temperature": 0.9,
                "frequency_penalty": 0.5,
                "presence_penalty": 0.5,
                "response_format": { "type": "json_object" },
                "messages": [
                    { "role": "user", "content": system }
                ]
            }));

        Box::pin(async move {
            let res = req.send().await.map_err(|e| e.to_string())?;
            let data: serde_json::Value = res.json().await.map_err(|e| e.to_string())?;
            
            let content = data["choices"][0]["message"]["content"]
                .as_str()
                .ok_or_else(|| format!("Invalid response format: {}", data))?;
                
            let decision: JarvisAction = serde_json::from_str(content.trim())
                .map_err(|e| format!("Failed to parse JSON decision: {} (Raw: {})", e, content))?;

            Ok(decision)
        })
    }
}
