use crate::config::AppConfig;
use tauri::AppHandle;
use tauri_plugin_autostart::MacosLauncher;

#[tauri::command]
pub async fn get_settings(app: AppHandle) -> Result<AppConfig, String> {
    AppConfig::load(&app).map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn save_settings(app: AppHandle, config: AppConfig) -> Result<(), String> {
    config.save(&app).map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn get_autostart_enabled(app: AppHandle) -> Result<bool, String> {
    use tauri_plugin_autostart::ManagerExt;
    app.autolaunch()
        .is_enabled()
        .map_err(|e| format!("Failed to check autostart: {e}"))
}

#[tauri::command]
pub async fn set_autostart_enabled(app: AppHandle, enabled: bool) -> Result<(), String> {
    use tauri_plugin_autostart::ManagerExt;
    let manager = app.autolaunch();
    if enabled {
        manager
            .enable()
            .map_err(|e| format!("Failed to enable autostart: {e}"))
    } else {
        manager
            .disable()
            .map_err(|e| format!("Failed to disable autostart: {e}"))
    }
}

// Suppress unused import warning — MacosLauncher is used in lib.rs init
const _: () = {
    fn _assert_used(_: MacosLauncher) {}
};
