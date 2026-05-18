use std::os::windows::process::CommandExt;
use std::process::Command;
use std::sync::Mutex;
use tauri::{AppHandle, Emitter, Manager};

const CREATE_NO_WINDOW: u32 = 0x08000000;

pub struct PendingTranslateContent(pub Mutex<Option<(String, String, bool)>>);

impl Default for PendingTranslateContent {
    fn default() -> Self {
        Self(Mutex::new(None))
    }
}

#[tauri::command]
pub async fn resize_window(
    app: AppHandle,
    width: f64,
    height: f64,
) -> Result<(), String> {
    let window = app
        .get_webview_window("main")
        .ok_or("Window not found")?;

    window
        .set_size(tauri::Size::Logical(tauri::LogicalSize {
            width,
            height,
        }))
        .map_err(|e| e.to_string())?;

    Ok(())
}

#[tauri::command]
pub async fn center_window(app: AppHandle) -> Result<(), String> {
    let window = app
        .get_webview_window("main")
        .ok_or("Window not found")?;

    window
        .set_position(tauri::Position::Physical(tauri::PhysicalPosition {
            x: 0,
            y: 0,
        }))
        .map_err(|e| e.to_string())?;

    Ok(())
}

#[tauri::command]
pub fn take_screenshot() -> Result<(), String> {
    Command::new("cmd")
        .args(["/C", "start", "ms-screenclip:"])
        .creation_flags(CREATE_NO_WINDOW)
        .spawn()
        .map_err(|e| format!("Failed to launch screenshot tool: {}", e))?;

    Ok(())
}

#[tauri::command]
pub async fn open_translate_window(
    app: AppHandle,
    original_text: String,
    translated_text: String,
    is_translating: bool,
) -> Result<(), String> {
    if let Some(pending) = app.try_state::<PendingTranslateContent>() {
        *pending.0.lock().unwrap() = Some((original_text.clone(), translated_text.clone(), is_translating));
    }
    
    if let Some(window) = app.get_webview_window("translate") {
        let _ = window.show();
        let _ = window.set_focus();
        let _ = app.emit("translate-content", serde_json::json!({
            "originalText": original_text,
            "translatedText": translated_text,
            "isTranslating": is_translating
        }));
    } else {
        let _ = tauri::WebviewWindowBuilder::new(
            &app,
            "translate",
            tauri::WebviewUrl::App("translate.html".into()),
        )
        .title("翻译")
        .inner_size(500.0, 400.0)
        .min_inner_size(500.0, 400.0)
        .resizable(true)
        .center()
        .build();
    }
    
    Ok(())
}

#[tauri::command]
pub async fn get_pending_translate_content(
    app: AppHandle,
) -> Result<Option<(String, String, bool)>, String> {
    if let Some(pending) = app.try_state::<PendingTranslateContent>() {
        let content = pending.0.lock().unwrap().take();
        Ok(content)
    } else {
        Ok(None)
    }
}

#[tauri::command]
pub async fn close_translate_window(app: AppHandle) -> Result<(), String> {
    if let Some(window) = app.get_webview_window("translate") {
        window.close().map_err(|e| e.to_string())?;
    }
    Ok(())
}
