use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;
use tauri::{AppHandle, Manager};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppConfig {
    pub provider: String,
    pub api_key: String,
    pub model: String,
    pub persona: String,
    pub hotkey: String,
    pub auto_start: bool,
    pub auto_hide_seconds: u32,
    #[serde(default = "default_stt_engine")]
    pub stt_engine: String,
    #[serde(default = "default_tts_engine")]
    pub tts_engine: String,
    #[serde(default)]
    pub tts_voice: String,
    #[serde(default = "default_tts_speed")]
    pub tts_speed: f32,
    #[serde(default = "default_tts_enabled")]
    pub tts_enabled: bool,
    #[serde(default)]
    pub onboarding_complete: bool,
    #[serde(default)]
    pub budget_weekly_usd: f32,
    #[serde(default)]
    pub wake_word_enabled: bool,
}

fn default_stt_engine() -> String {
    "auto".to_string()
}

fn default_tts_engine() -> String {
    "webspeech".to_string()
}

fn default_tts_speed() -> f32 {
    1.0
}

fn default_tts_enabled() -> bool {
    true
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            provider: "anthropic".to_string(),
            api_key: String::new(),
            model: "claude-sonnet-4-6".to_string(),
            persona: "friendly".to_string(),
            hotkey: "Alt+Space".to_string(),
            auto_start: false,
            auto_hide_seconds: 8,
            stt_engine: "auto".to_string(),
            tts_engine: "webspeech".to_string(),
            tts_voice: String::new(),
            tts_speed: 1.0,
            tts_enabled: true,
            onboarding_complete: false,
            budget_weekly_usd: 15.0,
            wake_word_enabled: false,
        }
    }
}

impl AppConfig {
    fn config_path(app: &AppHandle) -> PathBuf {
        let data_dir = app
            .path()
            .app_data_dir()
            .unwrap_or_else(|_| PathBuf::from("."));
        data_dir.join("config.toml")
    }

    pub fn load(app: &AppHandle) -> Result<Self, Box<dyn std::error::Error>> {
        let path = Self::config_path(app);
        if path.exists() {
            let content = fs::read_to_string(&path)?;
            let config: AppConfig = toml::from_str(&content)?;
            Ok(config)
        } else {
            Ok(Self::default())
        }
    }

    pub fn save(&self, app: &AppHandle) -> Result<(), Box<dyn std::error::Error>> {
        let path = Self::config_path(app);
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        let content = toml::to_string_pretty(self)?;
        fs::write(&path, content)?;
        Ok(())
    }
}
