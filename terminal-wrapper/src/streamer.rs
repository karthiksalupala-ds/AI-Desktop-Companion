use futures_util::{SinkExt, StreamExt};
use tokio_tungstenite::{connect_async, tungstenite::protocol::Message};
use serde::{Serialize, Deserialize};
use crate::provider::CompilerDiagnostic;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TerminalSession {
    pub session_id: String,
    pub command: String,
    pub started_at: String,
    pub ended_at: Option<String>,
    pub duration_ms: u64,
    pub status: String, // "running", "success", "failed", "cancelled"
    pub warnings: u32,
    pub errors: u32,
    pub diagnostics: Vec<CompilerDiagnostic>,
    // For specific high-level events parsed
    pub last_event: Option<String>,
}

impl TerminalSession {
    pub fn new(command: &str) -> Self {
        Self {
            session_id: Uuid::new_v4().to_string(),
            command: command.to_string(),
            started_at: chrono::Utc::now().to_rfc3339(),
            ended_at: None,
            duration_ms: 0,
            status: "running".to_string(),
            warnings: 0,
            errors: 0,
            diagnostics: Vec::new(),
            last_event: None,
        }
    }
}

// In the pet ide_server.rs, we receive `IdePayload`.
// Let's extend it or just map TerminalSession into it.
// We'll send an IdePayload with `r#type: "terminal_session"`
// and embed the session JSON as a string in `stdout`.
#[derive(Debug, Serialize, Deserialize)]
pub struct IdePayload {
    pub r#type: String,
    pub command: Option<String>,
    pub stdout: Option<String>,
    pub exit_code: Option<i32>,
}

pub struct Streamer {
    tx: futures_util::stream::SplitSink<tokio_tungstenite::WebSocketStream<tokio_tungstenite::MaybeTlsStream<tokio::net::TcpStream>>, Message>,
}

impl Streamer {
    pub async fn connect() -> Result<Self, String> {
        let url = "ws://127.0.0.1:4821/ws";
        let (ws_stream, _) = connect_async(url).await.map_err(|e| format!("Failed to connect to Tauri WS: {}", e))?;
        let (write, _) = ws_stream.split();
        Ok(Self { tx: write })
    }

    pub async fn send_session(&mut self, session: &TerminalSession) -> Result<(), String> {
        let json_session = serde_json::to_string(session).unwrap();
        let payload = IdePayload {
            r#type: "terminal_session".to_string(),
            command: Some(session.command.clone()),
            stdout: Some(json_session),
            exit_code: if session.status == "success" { Some(0) } else if session.status == "failed" { Some(1) } else { None },
        };
        let msg = serde_json::to_string(&payload).unwrap();
        self.tx.send(Message::Text(msg)).await.map_err(|e| e.to_string())
    }
}
