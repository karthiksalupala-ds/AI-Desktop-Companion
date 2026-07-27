use async_trait::async_trait;
use tokio::sync::mpsc;
use serde::{Serialize, Deserialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CompilerDiagnostic {
    pub file: String,
    pub line: u32,
    pub column: u32,
    pub message: String,
    pub severity: String, // "error", "warning"
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum TerminalEvent {
    Started { command: String },
    StdoutLine(String),
    StderrLine(String),
    Diagnostic(CompilerDiagnostic),
    Finished { exit_code: i32, duration_ms: u64 },
}

#[async_trait]
pub trait TerminalProvider {
    async fn spawn(&mut self, command: &str, args: &[String], tx: mpsc::Sender<TerminalEvent>) -> Result<(), String>;
    async fn wait(&mut self) -> Result<i32, String>;
}

pub struct DefaultTerminalProvider {
    child: Option<tokio::process::Child>,
}

impl DefaultTerminalProvider {
    pub fn new() -> Self {
        Self { child: None }
    }
}

#[async_trait]
impl TerminalProvider for DefaultTerminalProvider {
    async fn spawn(&mut self, command: &str, args: &[String], tx: mpsc::Sender<TerminalEvent>) -> Result<(), String> {
        use std::process::Stdio;
        use tokio::io::{AsyncBufReadExt, BufReader};
        
        let mut cmd = tokio::process::Command::new(command);
        cmd.args(args);
        cmd.stdout(Stdio::piped());
        cmd.stderr(Stdio::piped());
        
        // Pass through stdin so interactive commands work
        cmd.stdin(Stdio::inherit());

        let mut child = cmd.spawn().map_err(|e| format!("Failed to spawn command: {}", e))?;
        
        let stdout = child.stdout.take().expect("Failed to open stdout");
        let stderr = child.stderr.take().expect("Failed to open stderr");
        
        let tx_out = tx.clone();
        tokio::spawn(async move {
            let mut reader = BufReader::new(stdout).lines();
            while let Ok(Some(line)) = reader.next_line().await {
                // Echo live to standard output immediately
                println!("{}", line);
                let _ = tx_out.send(TerminalEvent::StdoutLine(line)).await;
            }
        });

        let tx_err = tx.clone();
        tokio::spawn(async move {
            let mut reader = BufReader::new(stderr).lines();
            while let Ok(Some(line)) = reader.next_line().await {
                eprintln!("{}", line);
                let _ = tx_err.send(TerminalEvent::StderrLine(line)).await;
            }
        });

        self.child = Some(child);
        Ok(())
    }

    async fn wait(&mut self) -> Result<i32, String> {
        if let Some(mut child) = self.child.take() {
            let status = child.wait().await.map_err(|e| format!("Wait failed: {}", e))?;
            Ok(status.code().unwrap_or(1))
        } else {
            Err("No process running".to_string())
        }
    }
}

