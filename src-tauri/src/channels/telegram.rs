use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
struct TelegramUpdate {
    update_id: i64,
    message: Option<TelegramMessage>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct TelegramMessage {
    message_id: i64,
    from: Option<TelegramUser>,
    chat: TelegramChat,
    text: Option<String>,
    voice: Option<TelegramVoice>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct TelegramUser {
    id: i64,
    first_name: String,
    last_name: Option<String>,
    username: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct TelegramChat {
    id: i64,
    #[serde(rename = "type")]
    chat_type: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct TelegramVoice {
    file_id: String,
    duration: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct GetUpdatesResponse {
    ok: bool,
    result: Vec<TelegramUpdate>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct SendMessageResponse {
    ok: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct GetFileResponse {
    ok: bool,
    result: Option<TelegramFile>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct TelegramFile {
    file_path: Option<String>,
}

/// Incoming message from Telegram
#[derive(Debug, Clone)]
pub struct IncomingMessage {
    pub chat_id: i64,
    pub sender_name: String,
    pub text: String,
    #[allow(dead_code)]
    pub is_voice: bool,
    #[allow(dead_code)]
    pub update_id: i64,
}

pub struct TelegramBot {
    token: String,
    client: reqwest::Client,
    last_update_id: i64,
}

impl TelegramBot {
    pub fn new(token: &str) -> Self {
        Self {
            token: token.to_string(),
            client: reqwest::Client::new(),
            last_update_id: 0,
        }
    }

    fn api_url(&self, method: &str) -> String {
        format!("https://api.telegram.org/bot{}/{}", self.token, method)
    }

    /// Validate the bot token by calling getMe
    pub async fn validate_token(&self) -> Result<String, String> {
        let url = self.api_url("getMe");
        let resp = self
            .client
            .get(&url)
            .send()
            .await
            .map_err(|e| format!("Failed to reach Telegram: {e}"))?;

        if !resp.status().is_success() {
            return Err("Invalid Telegram bot token.".to_string());
        }

        let data: serde_json::Value = resp
            .json()
            .await
            .map_err(|e| format!("Failed to parse response: {e}"))?;

        let name = data
            .get("result")
            .and_then(|r| r.get("first_name"))
            .and_then(|n| n.as_str())
            .unwrap_or("Bot");

        Ok(name.to_string())
    }

    /// Poll for new messages (long polling)
    pub async fn get_updates(&mut self) -> Result<Vec<IncomingMessage>, String> {
        let url = self.api_url("getUpdates");
        let body = serde_json::json!({
            "offset": self.last_update_id + 1,
            "timeout": 10,
            "allowed_updates": ["message"]
        });

        let resp = self
            .client
            .post(&url)
            .json(&body)
            .send()
            .await
            .map_err(|e| format!("Telegram poll error: {e}"))?;

        let data: GetUpdatesResponse = resp
            .json()
            .await
            .map_err(|e| format!("Failed to parse updates: {e}"))?;

        if !data.ok {
            return Err("Telegram API returned error.".to_string());
        }

        let mut messages = Vec::new();

        for update in data.result {
            self.last_update_id = update.update_id;

            if let Some(msg) = update.message {
                let sender = msg
                    .from
                    .map(|u| {
                        if let Some(last) = u.last_name {
                            format!("{} {}", u.first_name, last)
                        } else {
                            u.first_name
                        }
                    })
                    .unwrap_or_else(|| "Unknown".to_string());

                // Handle text messages
                if let Some(text) = msg.text {
                    messages.push(IncomingMessage {
                        chat_id: msg.chat.id,
                        sender_name: sender,
                        text,
                        is_voice: false,
                        update_id: update.update_id,
                    });
                } else if let Some(voice) = msg.voice {
                    match self.download_voice_file(&voice.file_id).await {
                        Ok(audio_bytes) => {
                            // For now, note it as voice — STT integration will come later
                            let _ = audio_bytes;
                            messages.push(IncomingMessage {
                                chat_id: msg.chat.id,
                                sender_name: sender,
                                text: "[Voice message received — STT processing not yet available]"
                                    .to_string(),
                                is_voice: true,
                                update_id: update.update_id,
                            });
                        }
                        Err(e) => {
                            eprintln!("Failed to download voice: {e}");
                        }
                    }
                }
            }
        }

        Ok(messages)
    }

    /// Send a text message to a chat
    pub async fn send_message(&self, chat_id: i64, text: &str) -> Result<(), String> {
        let url = self.api_url("sendMessage");
        let body = serde_json::json!({
            "chat_id": chat_id,
            "text": text,
            "parse_mode": "Markdown"
        });

        let resp = self
            .client
            .post(&url)
            .json(&body)
            .send()
            .await
            .map_err(|e| format!("Failed to send message: {e}"))?;

        let data: SendMessageResponse = resp
            .json()
            .await
            .map_err(|e| format!("Failed to parse send response: {e}"))?;

        if !data.ok {
            return Err("Failed to send Telegram message.".to_string());
        }

        Ok(())
    }

    /// Download a voice message file
    async fn download_voice_file(&self, file_id: &str) -> Result<Vec<u8>, String> {
        // Step 1: Get file path
        let url = self.api_url("getFile");
        let body = serde_json::json!({ "file_id": file_id });

        let resp = self
            .client
            .post(&url)
            .json(&body)
            .send()
            .await
            .map_err(|e| format!("getFile error: {e}"))?;

        let data: GetFileResponse = resp
            .json()
            .await
            .map_err(|e| format!("Parse error: {e}"))?;

        let file_path = data
            .result
            .and_then(|f| f.file_path)
            .ok_or("No file path returned.")?;

        // Step 2: Download file
        let download_url = format!(
            "https://api.telegram.org/file/bot{}/{}",
            self.token, file_path
        );

        let bytes = self
            .client
            .get(&download_url)
            .send()
            .await
            .map_err(|e| format!("Download error: {e}"))?
            .bytes()
            .await
            .map_err(|e| format!("Read error: {e}"))?;

        Ok(bytes.to_vec())
    }
}
