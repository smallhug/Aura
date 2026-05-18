use clipboard_rs::{Clipboard, ClipboardContext};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ClipboardContent {
    pub text: String,
}

#[tauri::command]
pub fn read_clipboard() -> Result<ClipboardContent, String> {
    let ctx = ClipboardContext::new()
        .map_err(|e| format!("Failed to create clipboard context: {}", e))?;

    let text = ctx
        .get_text()
        .map_err(|e| format!("Failed to read clipboard: {}", e))?;

    Ok(ClipboardContent { text })
}

#[tauri::command]
pub fn write_clipboard(text: String) -> Result<(), String> {
    let ctx = ClipboardContext::new()
        .map_err(|e| format!("Failed to create clipboard context: {}", e))?;

    ctx.set_text(text)
        .map_err(|e| format!("Failed to write to clipboard: {}", e))?;

    Ok(())
}
