use std::path::PathBuf;
use tauri::{AppHandle, Manager};

/// TTS engine options
#[derive(Debug, Clone, PartialEq)]
#[allow(dead_code)]
pub enum TtsEngine {
    OpenAI,
    Kokoro,
    Piper,
    WebSpeech,
}

/// Synthesize text to audio bytes using OpenAI TTS API.
pub async fn synthesize_openai(
    api_key: &str,
    text: &str,
    voice: &str,
    speed: f32,
) -> Result<Vec<u8>, String> {
    if api_key.is_empty() {
        return Err("No API key set for TTS. Go to Settings to add your OpenAI API key.".to_string());
    }

    let voice = if voice.is_empty() { "alloy" } else { voice };
    let speed = if speed == 0.0 { 1.0 } else { speed };

    let body = serde_json::json!({
        "model": "tts-1",
        "input": text,
        "voice": voice,
        "speed": speed,
        "response_format": "mp3"
    });

    let client = reqwest::Client::new();
    let response = client
        .post("https://api.openai.com/v1/audio/speech")
        .header("Authorization", format!("Bearer {api_key}"))
        .header("Content-Type", "application/json")
        .json(&body)
        .send()
        .await
        .map_err(|e| format!("Failed to reach OpenAI TTS: {e}"))?;

    if !response.status().is_success() {
        let status = response.status();
        let body = response.text().await.unwrap_or_default();
        return Err(format!("OpenAI TTS error ({status}): {body}"));
    }

    let bytes = response
        .bytes()
        .await
        .map_err(|e| format!("Failed to read TTS audio: {e}"))?;

    Ok(bytes.to_vec())
}

/// Synthesize text using a local TTS sidecar (Kokoro or Piper).
/// Returns WAV audio bytes.
pub async fn synthesize_local(
    app: &AppHandle,
    text: &str,
    engine: &str,
    voice: &str,
    speed: f32,
) -> Result<Vec<u8>, String> {
    let resource_dir = app
        .path()
        .resource_dir()
        .unwrap_or_else(|_| PathBuf::from("."));

    let data_dir = app
        .path()
        .app_data_dir()
        .unwrap_or_else(|_| PathBuf::from("."));

    let binary_name = match engine {
        "kokoro" => "kokoro-tts",
        "piper" => "piper",
        _ => return Err(format!("Unknown local TTS engine: {engine}")),
    };

    let binary_path = resource_dir.join(binary_name);
    if !binary_path.exists() {
        return Err(format!(
            "{engine} TTS binary not found. Using browser speech synthesis instead."
        ));
    }

    let output_path = data_dir.join("tts_output.wav");
    let voice_arg = if voice.is_empty() {
        "default".to_string()
    } else {
        voice.to_string()
    };

    let mut cmd = tokio::process::Command::new(&binary_path);
    cmd.arg("--text").arg(text);
    cmd.arg("--voice").arg(&voice_arg);
    cmd.arg("--output").arg(&output_path);

    if speed != 0.0 && speed != 1.0 {
        cmd.arg("--speed").arg(speed.to_string());
    }

    let output = cmd
        .output()
        .await
        .map_err(|e| format!("Failed to run {engine} TTS: {e}"))?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Err(format!("{engine} TTS failed: {stderr}"));
    }

    let audio_bytes = std::fs::read(&output_path)
        .map_err(|e| format!("Failed to read TTS output: {e}"))?;

    let _ = std::fs::remove_file(&output_path);

    Ok(audio_bytes)
}

/// Split text into sentences for streaming TTS.
pub fn split_into_sentences(text: &str) -> Vec<String> {
    let mut sentences = Vec::new();
    let mut current = String::new();

    for ch in text.chars() {
        current.push(ch);
        if matches!(ch, '.' | '!' | '?') {
            let trimmed = current.trim().to_string();
            if !trimmed.is_empty() {
                sentences.push(trimmed);
            }
            current.clear();
        }
    }

    // Remaining text without sentence-ending punctuation
    let trimmed = current.trim().to_string();
    if !trimmed.is_empty() {
        sentences.push(trimmed);
    }

    sentences
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_split_sentences() {
        let text = "Hello there! How are you? I'm doing well.";
        let sentences = split_into_sentences(text);
        assert_eq!(sentences.len(), 3);
        assert_eq!(sentences[0], "Hello there!");
        assert_eq!(sentences[1], "How are you?");
        assert_eq!(sentences[2], "I'm doing well.");
    }

    #[test]
    fn test_split_no_punctuation() {
        let sentences = split_into_sentences("Just a fragment");
        assert_eq!(sentences.len(), 1);
        assert_eq!(sentences[0], "Just a fragment");
    }

    #[test]
    fn test_split_empty() {
        let sentences = split_into_sentences("");
        assert!(sentences.is_empty());
    }
}
