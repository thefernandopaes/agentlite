#![allow(dead_code)]
use serde::{Deserialize, Serialize};

/// WhatsApp connection state
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum WhatsAppState {
    Disconnected,
    WaitingForQR,
    Connected,
    Error(String),
}

/// Incoming WhatsApp message
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WhatsAppMessage {
    pub from: String,
    pub from_name: String,
    pub body: String,
    pub is_voice: bool,
    pub timestamp: i64,
}

/// WhatsApp Web bridge via a Node.js sidecar process.
/// Uses whatsapp-web.js (Baileys) running as a subprocess
/// that communicates via stdin/stdout JSON lines.
pub struct WhatsAppBridge {
    state: WhatsAppState,
    #[allow(dead_code)]
    process: Option<tokio::process::Child>,
}

impl WhatsAppBridge {
    pub fn new() -> Self {
        Self {
            state: WhatsAppState::Disconnected,
            process: None,
        }
    }

    pub fn state(&self) -> &WhatsAppState {
        &self.state
    }

    /// Start the WhatsApp Web bridge sidecar.
    /// The sidecar is a Node.js script that uses whatsapp-web.js.
    /// It outputs JSON lines: {"type": "qr", "data": "..."} or {"type": "message", ...}
    pub async fn connect(&mut self, sidecar_path: &str) -> Result<String, String> {
        // Check if the sidecar script exists
        if !std::path::Path::new(sidecar_path).exists() {
            return Err(format!(
                "WhatsApp bridge not found at {sidecar_path}. \
                 WhatsApp integration requires the whatsapp-bridge sidecar to be installed."
            ));
        }

        self.state = WhatsAppState::WaitingForQR;

        // Start the Node.js sidecar
        let child = tokio::process::Command::new("node")
            .arg(sidecar_path)
            .stdin(std::process::Stdio::piped())
            .stdout(std::process::Stdio::piped())
            .stderr(std::process::Stdio::piped())
            .spawn()
            .map_err(|e| format!("Failed to start WhatsApp bridge: {e}"))?;

        self.process = Some(child);

        // The sidecar will output a QR code data URL that the frontend can display
        // For now, return a placeholder — real QR reading requires async stdout parsing
        Ok("WhatsApp bridge started. Waiting for QR code...".to_string())
    }

    /// Disconnect the WhatsApp bridge
    pub async fn disconnect(&mut self) -> Result<(), String> {
        if let Some(mut proc) = self.process.take() {
            let _ = proc.kill().await;
        }
        self.state = WhatsAppState::Disconnected;
        Ok(())
    }

    /// Send a message to a WhatsApp contact/group
    pub async fn send_message(&self, _to: &str, _text: &str) -> Result<(), String> {
        if self.state != WhatsAppState::Connected {
            return Err("WhatsApp is not connected.".to_string());
        }

        // Send command to sidecar via stdin
        // Format: {"type": "send", "to": "...", "text": "..."}
        // This requires the stdin pipe to be stored and used

        Err("WhatsApp message sending is not yet fully implemented. The bridge sidecar needs to be installed.".to_string())
    }
}
