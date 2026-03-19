use crate::agent::providers::ChatMessage;
use crate::agent::runtime;
use crate::channels::telegram::TelegramBot;
use crate::config::AppConfig;
use rusqlite::Connection;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::sync::Arc;
use tauri::{AppHandle, Emitter, Manager};
use tokio::sync::Mutex;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Channel {
    pub id: String,
    pub channel_type: String,
    pub name: String,
    pub enabled: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChannelMessage {
    pub id: String,
    pub channel_id: String,
    pub channel_type: String,
    pub sender: String,
    pub content: String,
    pub response: Option<String>,
    pub direction: String,
    pub timestamp: i64,
}

/// Shared state for the channel manager
pub struct ChannelManager {
    #[allow(dead_code)]
    pub telegram_bot: Option<TelegramBot>,
    pub telegram_running: bool,
}

impl Default for ChannelManager {
    fn default() -> Self {
        Self {
            telegram_bot: None,
            telegram_running: false,
        }
    }
}

fn db_path(app: &AppHandle) -> PathBuf {
    let data_dir = app
        .path()
        .app_data_dir()
        .unwrap_or_else(|_| PathBuf::from("."));
    data_dir.join("agentlite.db")
}

fn now_timestamp() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs() as i64
}

fn generate_id() -> String {
    let t = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos();
    format!("ch_{:032x}", t)
}

/// Save a channel to the database
pub fn save_channel(
    app: &AppHandle,
    channel_type: &str,
    name: &str,
    config_json: &str,
) -> Result<Channel, String> {
    let path = db_path(app);
    let conn = Connection::open(&path).map_err(|e| format!("DB error: {e}"))?;

    let id = generate_id();
    let timestamp = now_timestamp();

    conn.execute(
        "INSERT INTO channels (id, channel_type, name, config_json, enabled, created_at) VALUES (?1, ?2, ?3, ?4, 1, ?5)",
        rusqlite::params![id, channel_type, name, config_json, timestamp],
    )
    .map_err(|e| format!("Failed to save channel: {e}"))?;

    Ok(Channel {
        id,
        channel_type: channel_type.to_string(),
        name: name.to_string(),
        enabled: true,
    })
}

/// Get all channels
pub fn get_channels(app: &AppHandle) -> Result<Vec<Channel>, String> {
    let path = db_path(app);
    let conn = Connection::open(&path).map_err(|e| format!("DB error: {e}"))?;

    let mut stmt = conn
        .prepare("SELECT id, channel_type, name, enabled FROM channels ORDER BY created_at DESC")
        .map_err(|e| format!("Query error: {e}"))?;

    let channels = stmt
        .query_map([], |row| {
            Ok(Channel {
                id: row.get(0)?,
                channel_type: row.get(1)?,
                name: row.get(2)?,
                enabled: row.get::<_, i32>(3)? == 1,
            })
        })
        .map_err(|e| format!("Query error: {e}"))?
        .filter_map(|r| r.ok())
        .collect();

    Ok(channels)
}

/// Delete a channel
pub fn delete_channel(app: &AppHandle, id: &str) -> Result<(), String> {
    let path = db_path(app);
    let conn = Connection::open(&path).map_err(|e| format!("DB error: {e}"))?;

    conn.execute("DELETE FROM channels WHERE id = ?1", rusqlite::params![id])
        .map_err(|e| format!("Failed to delete channel: {e}"))?;

    conn.execute(
        "DELETE FROM channel_messages WHERE channel_id = ?1",
        rusqlite::params![id],
    )
    .map_err(|e| format!("Failed to delete channel messages: {e}"))?;

    Ok(())
}

/// Record a channel message
fn record_message(
    app: &AppHandle,
    channel_id: &str,
    sender: &str,
    content: &str,
    response: Option<&str>,
    direction: &str,
) -> Result<(), String> {
    let path = db_path(app);
    let conn = Connection::open(&path).map_err(|e| format!("DB error: {e}"))?;

    let id = generate_id();
    let timestamp = now_timestamp();

    conn.execute(
        "INSERT INTO channel_messages (id, channel_id, sender, content, response, direction, timestamp) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
        rusqlite::params![id, channel_id, sender, content, response, direction, timestamp],
    )
    .map_err(|e| format!("Failed to record message: {e}"))?;

    Ok(())
}

/// Get recent messages for a channel
pub fn get_channel_messages(
    app: &AppHandle,
    channel_id: &str,
    limit: u32,
) -> Result<Vec<ChannelMessage>, String> {
    let path = db_path(app);
    let conn = Connection::open(&path).map_err(|e| format!("DB error: {e}"))?;

    let mut stmt = conn
        .prepare(
            "SELECT m.id, m.channel_id, c.channel_type, m.sender, m.content, m.response, m.direction, m.timestamp
             FROM channel_messages m
             JOIN channels c ON m.channel_id = c.id
             WHERE m.channel_id = ?1
             ORDER BY m.timestamp DESC LIMIT ?2",
        )
        .map_err(|e| format!("Query error: {e}"))?;

    let messages = stmt
        .query_map(rusqlite::params![channel_id, limit], |row| {
            Ok(ChannelMessage {
                id: row.get(0)?,
                channel_id: row.get(1)?,
                channel_type: row.get(2)?,
                sender: row.get(3)?,
                content: row.get(4)?,
                response: row.get(5)?,
                direction: row.get(6)?,
                timestamp: row.get(7)?,
            })
        })
        .map_err(|e| format!("Query error: {e}"))?
        .filter_map(|r| r.ok())
        .collect();

    Ok(messages)
}

/// Start the Telegram bot polling loop
pub async fn start_telegram_polling(
    app: AppHandle,
    channel_id: String,
    token: String,
    manager: Arc<Mutex<ChannelManager>>,
) {
    let mut bot = TelegramBot::new(&token);

    {
        let mut mgr = manager.lock().await;
        mgr.telegram_running = true;
    }

    loop {
        // Check if still running
        {
            let mgr = manager.lock().await;
            if !mgr.telegram_running {
                break;
            }
        }

        match bot.get_updates().await {
            Ok(messages) => {
                for msg in messages {
                    // Record incoming message
                    let _ = record_message(
                        &app,
                        &channel_id,
                        &msg.sender_name,
                        &msg.text,
                        None,
                        "incoming",
                    );

                    // Emit event so frontend knows
                    let _ = app.emit(
                        "channel:message",
                        serde_json::json!({
                            "channel_id": channel_id,
                            "channel_type": "telegram",
                            "sender": msg.sender_name,
                            "content": msg.text,
                        }),
                    );

                    // Process through the agent
                    let config = AppConfig::load(&app).unwrap_or_default();
                    let history = vec![ChatMessage {
                        role: "user".to_string(),
                        content: msg.text.clone(),
                    }];

                    match runtime::process_message(&app, &config, &history).await {
                        Ok(response) => {
                            let response_text = match response {
                                runtime::AgentResponse::Text { content } => content,
                                runtime::AgentResponse::ToolResult { content, .. } => content,
                                runtime::AgentResponse::PendingAction { tool_call } => {
                                    format!(
                                        "I'd like to {}. Please reply 'yes' or 'no'.",
                                        tool_call.description
                                    )
                                }
                            };

                            // Send response back to Telegram
                            if let Err(e) = bot.send_message(msg.chat_id, &response_text).await {
                                eprintln!("Failed to send Telegram reply: {e}");
                            }

                            // Record response
                            let _ = record_message(
                                &app,
                                &channel_id,
                                "AgentLite",
                                &response_text,
                                None,
                                "outgoing",
                            );
                        }
                        Err(e) => {
                            let error_msg = format!("Sorry, I encountered an error: {e}");
                            let _ = bot.send_message(msg.chat_id, &error_msg).await;
                        }
                    }
                }
            }
            Err(e) => {
                eprintln!("Telegram poll error: {e}");
                tokio::time::sleep(tokio::time::Duration::from_secs(5)).await;
            }
        }
    }
}
