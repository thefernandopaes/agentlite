use crate::config::AppConfig;
use crate::voice::{stt, tts};
use tauri::AppHandle;

// --- STT Commands ---

#[tauri::command]
pub async fn transcribe_audio(
    app: AppHandle,
    audio_data: Vec<u8>,
    model: String,
) -> Result<String, String> {
    let model_name = if model.is_empty() { "base" } else { &model };
    stt::transcribe_with_whisper(&app, audio_data, model_name).await
}

#[tauri::command]
pub async fn is_whisper_available(app: AppHandle) -> Result<bool, String> {
    Ok(stt::is_model_available(&app, "base"))
}

#[tauri::command]
pub async fn download_whisper_model(app: AppHandle, model: String) -> Result<String, String> {
    let model_name = if model.is_empty() { "base" } else { &model };
    let path = stt::download_model(&app, model_name).await?;
    Ok(path.to_string_lossy().to_string())
}

// --- TTS Commands ---

#[tauri::command]
pub async fn synthesize_speech(
    app: AppHandle,
    text: String,
    engine: String,
    voice: String,
    speed: f32,
) -> Result<Vec<u8>, String> {
    let config = AppConfig::load(&app).unwrap_or_default();

    match engine.as_str() {
        "openai" => {
            // Use OpenAI API key (same key used for chat if provider is openai)
            let api_key = &config.api_key;
            tts::synthesize_openai(api_key, &text, &voice, speed).await
        }
        "kokoro" | "piper" => {
            tts::synthesize_local(&app, &text, &engine, &voice, speed).await
        }
        "webspeech" | "" => {
            // Web Speech API is handled entirely in the frontend
            Err("WebSpeech TTS is handled in the browser. No backend call needed.".to_string())
        }
        _ => Err(format!("Unknown TTS engine: {engine}")),
    }
}

#[tauri::command]
pub fn split_text_for_tts(text: String) -> Vec<String> {
    tts::split_into_sentences(&text)
}

// --- Wake Word Commands ---

use crate::voice::wakeword::WakeWordDetector;
use std::sync::Arc;

#[tauri::command]
pub async fn enable_wake_word(
    app: AppHandle,
    state: tauri::State<'_, Arc<WakeWordDetector>>,
) -> Result<(), String> {
    state.enable(&app)
}

#[tauri::command]
pub async fn disable_wake_word(
    state: tauri::State<'_, Arc<WakeWordDetector>>,
) -> Result<(), String> {
    state.disable();
    Ok(())
}

#[tauri::command]
pub async fn get_wake_word_status(
    state: tauri::State<'_, Arc<WakeWordDetector>>,
) -> Result<WakeWordStatus, String> {
    Ok(WakeWordStatus {
        available: WakeWordDetector::is_available(),
        enabled: state.is_enabled(),
        running: state.is_running(),
    })
}

#[derive(serde::Serialize)]
pub struct WakeWordStatus {
    pub available: bool,
    pub enabled: bool,
    pub running: bool,
}
