pub mod commands;
pub mod services;

use commands::{AutoStartState, ConfigState, TranslatorState, window::PendingTranslateContent};
use tauri::{
    menu::{CheckMenuItem, Menu, MenuItem},
    tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent},
    Manager, WebviewWindowBuilder, WebviewUrl,
};

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_positioner::init())
        .plugin(tauri_plugin_dialog::init())
        .manage(TranslatorState::default())
        .manage(ConfigState::new())
        .manage(PendingTranslateContent::default())
        .manage(AutoStartState::new())
        .setup(|app| {
            let config_state = app.state::<ConfigState>();
            let auto_start_state = app.state::<AutoStartState>();
            let saved_position = config_state.window_state.read().position.clone();
            let auto_start_enabled = *auto_start_state.enabled.read();
            
            let settings_item = MenuItem::with_id(app, "settings", "设置", true, None::<&str>)?;
            let about_item = MenuItem::with_id(app, "about", "关于", true, None::<&str>)?;
            let auto_start_item = CheckMenuItem::with_id(app, "auto_start", "开机自启动", true, auto_start_enabled, None::<&str>)?;
            let quit_item = MenuItem::with_id(app, "quit", "退出", true, None::<&str>)?;
            let menu = Menu::with_items(app, &[&settings_item, &about_item, &auto_start_item, &quit_item])?;

            let _tray = TrayIconBuilder::new()
                .icon(app.default_window_icon().unwrap().clone())
                .menu(&menu)
                .show_menu_on_left_click(false)
                .on_menu_event(|app, event| match event.id.as_ref() {
                    "settings" => {
                        if let Some(window) = app.get_webview_window("settings") {
                            let _ = window.set_focus();
                        } else {
                            let _ = WebviewWindowBuilder::new(
                                app,
                                "settings",
                                WebviewUrl::App("settings.html".into()),
                            )
                            .title("设置")
                            .inner_size(500.0, 400.0)
                            .min_inner_size(500.0, 400.0)
                            .resizable(true)
                            .center()
                            .build();
                        }
                    }
                    "about" => {
                        if let Some(window) = app.get_webview_window("about") {
                            let _ = window.set_focus();
                        } else {
                            let _ = WebviewWindowBuilder::new(
                                app,
                                "about",
                                WebviewUrl::App("about.html".into()),
                            )
                            .title("关于")
                            .inner_size(500.0, 400.0)
                            .min_inner_size(500.0, 400.0)
                            .resizable(true)
                            .center()
                            .build();
                        }
                    }
                    "auto_start" => {
                        let state = app.state::<AutoStartState>();
                        let current = *state.enabled.read();
                        if let Err(e) = commands::set_auto_start_internal(!current, &state) {
                            eprintln!("Failed to set auto start: {}", e);
                        }
                    }
                    "quit" => {
                        app.exit(0);
                    }
                    _ => {}
                })
                .on_tray_icon_event(|tray, event| {
                    if let TrayIconEvent::Click {
                        button: MouseButton::Left,
                        button_state: MouseButtonState::Up,
                        ..
                    } = event
                    {
                        let app = tray.app_handle();
                        if let Some(window) = app.get_webview_window("main") {
                            let _ = window.show();
                            let _ = window.set_focus();
                        }
                    }
                })
                .build(app)?;

            if let Some(pos) = saved_position {
                if let Some(window) = app.get_webview_window("main") {
                    use tauri::Position;
                    let _ = window.set_position(Position::Physical(
                        tauri::PhysicalPosition { x: pos.x, y: pos.y }
                    ));
                }
            }

            let is_first_run = config_state.window_state.read().first_run;
            if is_first_run {
                let _ = WebviewWindowBuilder::new(
                    app,
                    "about",
                    WebviewUrl::App("about.html".into()),
                )
                .title("关于")
                .inner_size(500.0, 400.0)
                .min_inner_size(500.0, 400.0)
                .resizable(true)
                .center()
                .build();
            }

            #[cfg(debug_assertions)]
            {
                let window = app.get_webview_window("main").unwrap();
                window.open_devtools();
            }

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::translate::translate,
            commands::translate::detect_language,
            commands::clipboard::read_clipboard,
            commands::clipboard::write_clipboard,
            commands::config::get_config,
            commands::config::set_config,
            commands::window::resize_window,
            commands::window::center_window,
            commands::window::take_screenshot,
            commands::window::open_translate_window,
            commands::window::close_translate_window,
            commands::window::get_pending_translate_content,
            commands::config::get_appearance,
            commands::config::set_appearance,
            commands::config::select_background_image,
            commands::config::clear_background_image,
            commands::config::get_window_position,
            commands::config::save_window_position,
            commands::autostart::is_auto_start,
            commands::autostart::set_auto_start,
            commands::config::is_first_run,
            commands::config::mark_first_run_done,
            commands::config::get_app_data_paths,
            commands::config::open_path,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
