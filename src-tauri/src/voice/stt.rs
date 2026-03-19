#![allow(dead_code)]
use std::path::PathBuf;
use tauri::{AppHandle, Manager};

/// Get the models directory path
fn models_dir(app: &AppHandle) -> PathBuf {
    let data_dir = app
        .path()
        .app_data_dir()
        .unwrap_or_else(|_| PathBuf::from("."));
    data_dir.join("models")
}

/// Check if a whisper model is available locally
pub fn is_model_available(app: &AppHandle, model_name: &str) -> bool {
    let path = models_dir(app).join(format!("ggml-{model_name}.bin"));
    path.exists()
}

/// Get available model path
pub fn model_path(app: &AppHandle, model_name: &str) -> PathBuf {
    models_dir(app).join(format!("ggml-{model_name}.bin"))
}

/// Download a whisper model from Hugging Face
pub async fn download_model(app: &AppHandle, model_name: &str) -> Result<PathBuf, String> {
    let dir = models_dir(app);
    std::fs::create_dir_all(&dir).map_err(|e| format!("Failed to create models dir: {e}"))?;

    let filename = format!("ggml-{model_name}.bin");
    let dest = dir.join(&filename);

    if dest.exists() {
        return Ok(dest);
    }

    let url = format!(
        "https://huggingface.co/ggerganov/whisper.cpp/resolve/main/{filename}"
    );

    let client = reqwest::Client::new();
    let response = client
        .get(&url)
        .send()
        .await
        .map_err(|e| format!("Download failed: {e}"))?;

    if !response.status().is_success() {
        return Err(format!(
            "Download failed with status: {}",
            response.status()
        ));
    }

    let bytes = response
        .bytes()
        .await
        .map_err(|e| format!("Failed to read download: {e}"))?;

    std::fs::write(&dest, &bytes).map_err(|e| format!("Failed to save model: {e}"))?;

    Ok(dest)
}

/// Transcribe audio using whisper.cpp sidecar
/// Takes WAV audio bytes, returns transcribed text
pub async fn transcribe_with_whisper(
    app: &AppHandle,
    audio_data: Vec<u8>,
    model_name: &str,
) -> Result<String, String> {
    let model = model_path(app, model_name);
    if !model.exists() {
        return Err(format!(
            "Whisper model '{model_name}' not found. Please download it first."
        ));
    }

    // Write audio to temp file
    let data_dir = app
        .path()
        .app_data_dir()
        .unwrap_or_else(|_| PathBuf::from("."));
    let temp_wav = data_dir.join("temp_input.wav");
    std::fs::write(&temp_wav, &audio_data)
        .map_err(|e| format!("Failed to write temp audio: {e}"))?;

    // Look for whisper binary in sidecar location
    let whisper_bin = app
        .path()
        .resource_dir()
        .unwrap_or_else(|_| PathBuf::from("."))
        .join("whisper-cli");

    if !whisper_bin.exists() {
        return Err(
            "Whisper binary not found. Please install whisper.cpp or use Web Speech API.".to_string(),
        );
    }

    let output = tokio::process::Command::new(&whisper_bin)
        .arg("-m")
        .arg(&model)
        .arg("-f")
        .arg(&temp_wav)
        .arg("--no-timestamps")
        .arg("-nt")
        .output()
        .await
        .map_err(|e| format!("Failed to run whisper: {e}"))?;

    // Clean up temp file
    let _ = std::fs::remove_file(&temp_wav);

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Err(format!("Whisper transcription failed: {stderr}"));
    }

    let text = String::from_utf8_lossy(&output.stdout).trim().to_string();
    Ok(text)
}
