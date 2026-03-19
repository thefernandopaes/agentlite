mod agent;
mod budget;
mod channels;
mod commands;
mod config;
mod db;
mod voice;

use tauri::{
    menu::{Menu, MenuItem},
    tray::TrayIconBuilder,
    Emitter, Manager,
};

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_global_shortcut::Builder::new().build())
        .plugin(tauri_plugin_shell::init())
        .plugin(tauri_plugin_notification::init())
        .plugin(tauri_plugin_autostart::init(
            tauri_plugin_autostart::MacosLauncher::LaunchAgent,
            None,
        ))
        .setup(|app| {
            // Create tray menu
            let open_item = MenuItem::with_id(app, "open", "Open AgentLite", true, None::<&str>)?;
            let quick_voice_item =
                MenuItem::with_id(app, "quick_voice", "Quick Voice (Alt+Space)", true, None::<&str>)?;
            let settings_item =
                MenuItem::with_id(app, "settings", "Settings", true, None::<&str>)?;
            let quit_item = MenuItem::with_id(app, "quit", "Quit", true, None::<&str>)?;

            let menu = Menu::with_items(
                app,
                &[&open_item, &quick_voice_item, &settings_item, &quit_item],
            )?;

            let _tray = TrayIconBuilder::new()
                .menu(&menu)
                .tooltip("AgentLite")
                .on_menu_event(|app, event| match event.id.as_ref() {
                    "open" => {
                        if let Some(window) = app.get_webview_window("main") {
                            let _ = window.show();
                            let _ = window.set_focus();
                        }
                    }
                    "quick_voice" => {
                        commands::window::toggle_floating(app);
                    }
                    "settings" => {
                        if let Some(window) = app.get_webview_window("main") {
                            let _ = window.show();
                            let _ = window.set_focus();
                            let _ = window.emit("navigate", "settings");
                        }
                    }
                    "quit" => {
                        app.exit(0);
                    }
                    _ => {}
                })
                .on_tray_icon_event(|tray, event| {
                    if let tauri::tray::TrayIconEvent::Click { button, .. } = event {
                        if button == tauri::tray::MouseButton::Left {
                            let app = tray.app_handle();
                            if let Some(window) = app.get_webview_window("main") {
                                let _ = window.show();
                                let _ = window.set_focus();
                            }
                        }
                    }
                })
                .build(app)?;

            // Register global shortcut — try Alt+Space, fall back to Ctrl+Shift+A
            use tauri_plugin_global_shortcut::GlobalShortcutExt;
            let shortcuts = ["Alt+Space", "Ctrl+Shift+A"];
            let mut registered = false;
            for shortcut_str in &shortcuts {
                let app_handle = app.handle().clone();
                match app.global_shortcut().on_shortcut(*shortcut_str, move |_app, _shortcut, event| {
                    if event.state == tauri_plugin_global_shortcut::ShortcutState::Pressed {
                        commands::window::toggle_floating(&app_handle);
                    }
                }) {
                    Ok(()) => {
                        println!("Global shortcut registered: {shortcut_str}");
                        registered = true;
                        break;
                    }
                    Err(e) => {
                        eprintln!("Failed to register {shortcut_str}: {e}");
                    }
                }
            }
            if !registered {
                eprintln!("Warning: Could not register any global shortcut. Use the tray menu instead.");
            }

            // Intercept main window close → hide to tray instead of quit
            if let Some(main_window) = app.get_webview_window("main") {
                let handle = app.handle().clone();
                main_window.on_window_event(move |event| {
                    if let tauri::WindowEvent::CloseRequested { api, .. } = event {
                        api.prevent_close();
                        if let Some(win) = handle.get_webview_window("main") {
                            let _ = win.hide();
                        }
                    }
                });
            }

            // Initialize database
            let app_handle = app.handle().clone();
            tauri::async_runtime::spawn(async move {
                if let Err(e) = db::init_db(&app_handle) {
                    eprintln!("Failed to initialize database: {e}");
                }
            });

            Ok(())
        })
        .manage(commands::agent::AgentState::default())
        .manage(std::sync::Arc::new(
            voice::wakeword::WakeWordDetector::default(),
        ))
        .manage(std::sync::Arc::new(tokio::sync::Mutex::new(
            channels::manager::ChannelManager::default(),
        )))
        .invoke_handler(tauri::generate_handler![
            commands::agent::send_message,
            commands::agent::approve_action,
            commands::agent::deny_action,
            commands::agent::clear_history,
            commands::window::show_floating_orb,
            commands::window::hide_floating_orb,
            commands::window::show_main_window,
            commands::window::toggle_floating_orb,
            commands::settings::get_settings,
            commands::settings::save_settings,
            commands::settings::get_autostart_enabled,
            commands::settings::set_autostart_enabled,
            commands::voice::transcribe_audio,
            commands::voice::is_whisper_available,
            commands::voice::download_whisper_model,
            commands::voice::synthesize_speech,
            commands::voice::split_text_for_tts,
            commands::voice::enable_wake_word,
            commands::voice::disable_wake_word,
            commands::voice::get_wake_word_status,
            commands::budget::get_budget_summary,
            commands::memory::get_memory_facts,
            commands::memory::add_memory_fact,
            commands::memory::delete_memory_fact,
            commands::memory::forget_everything,
            commands::channels::connect_telegram,
            commands::channels::disconnect_channel,
            commands::channels::get_channels,
            commands::channels::get_channel_messages,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
