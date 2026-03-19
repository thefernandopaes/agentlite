use crate::channels::manager::{self, Channel, ChannelManager, ChannelMessage};
use crate::channels::telegram::TelegramBot;
use std::sync::Arc;
use tauri::{AppHandle, State};
use tokio::sync::Mutex;

/// Connect a Telegram bot
#[tauri::command]
pub async fn connect_telegram(
    app: AppHandle,
    token: String,
    state: State<'_, Arc<Mutex<ChannelManager>>>,
) -> Result<Channel, String> {
    // Validate the token first
    let bot = TelegramBot::new(&token);
    let bot_name = bot.validate_token().await?;

    // Save channel to database
    let config_json = serde_json::json!({ "token": token }).to_string();
    let channel = manager::save_channel(&app, "telegram", &bot_name, &config_json)?;

    // Start polling in background
    let channel_id = channel.id.clone();
    let manager = state.inner().clone();
    let app_clone = app.clone();
    tauri::async_runtime::spawn(async move {
        manager::start_telegram_polling(app_clone, channel_id, token, manager).await;
    });

    Ok(channel)
}

/// Disconnect a channel
#[tauri::command]
pub async fn disconnect_channel(
    app: AppHandle,
    channel_id: String,
    state: State<'_, Arc<Mutex<ChannelManager>>>,
) -> Result<(), String> {
    // Stop telegram polling if it's a telegram channel
    {
        let mut mgr = state.lock().await;
        mgr.telegram_running = false;
    }

    // Delete from database
    manager::delete_channel(&app, &channel_id)
}

/// Get all connected channels
#[tauri::command]
pub async fn get_channels(app: AppHandle) -> Result<Vec<Channel>, String> {
    manager::get_channels(&app)
}

/// Get messages for a specific channel
#[tauri::command]
pub async fn get_channel_messages(
    app: AppHandle,
    channel_id: String,
    limit: u32,
) -> Result<Vec<ChannelMessage>, String> {
    manager::get_channel_messages(&app, &channel_id, limit)
}
