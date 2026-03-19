use tauri::{AppHandle, Manager, WebviewUrl, WebviewWindowBuilder};

/// Toggle the floating orb window (called from tray menu and global shortcut)
pub fn toggle_floating(app: &AppHandle) {
    if let Some(window) = app.get_webview_window("floating") {
        if window.is_visible().unwrap_or(false) {
            let _ = window.hide();
        } else {
            let _ = window.show();
            let _ = window.set_focus();
        }
    } else {
        // Create the floating window on first use
        let _window = WebviewWindowBuilder::new(app, "floating", WebviewUrl::App("/".into()))
            .title("AgentLite Voice")
            .inner_size(400.0, 500.0)
            .decorations(false)
            .transparent(true)
            .always_on_top(true)
            .skip_taskbar(true)
            .center()
            .focused(true)
            .build();
    }
}

#[tauri::command]
pub async fn show_floating_orb(app: AppHandle) -> Result<(), String> {
    toggle_floating(&app);
    Ok(())
}

#[tauri::command]
pub async fn hide_floating_orb(app: AppHandle) -> Result<(), String> {
    if let Some(window) = app.get_webview_window("floating") {
        window.hide().map_err(|e| e.to_string())?;
    }
    Ok(())
}

#[tauri::command]
pub async fn show_main_window(app: AppHandle) -> Result<(), String> {
    if let Some(window) = app.get_webview_window("main") {
        window.show().map_err(|e| e.to_string())?;
        window.set_focus().map_err(|e| e.to_string())?;
    }
    Ok(())
}

#[tauri::command]
pub async fn toggle_floating_orb(app: AppHandle) -> Result<(), String> {
    toggle_floating(&app);
    Ok(())
}
