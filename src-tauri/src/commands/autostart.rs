use std::sync::Arc;
use parking_lot::RwLock;

pub struct AutoStartState {
    pub enabled: Arc<RwLock<bool>>,
}

impl AutoStartState {
    pub fn new() -> Self {
        Self {
            enabled: Arc::new(RwLock::new(is_auto_start_enabled())),
        }
    }
}

impl Default for AutoStartState {
    fn default() -> Self {
        Self::new()
    }
}

fn get_app_path() -> Option<String> {
    std::env::current_exe().ok().map(|p| p.to_string_lossy().to_string())
}

fn is_auto_start_enabled() -> bool {
    let app_path = match get_app_path() {
        Some(p) => p,
        None => return false,
    };
    
    let key = winreg::RegKey::predef(winreg::enums::HKEY_CURRENT_USER)
        .open_subkey(r"Software\Microsoft\Windows\CurrentVersion\Run");
    
    match key {
        Ok(key) => {
            let value: Result<String, _> = key.get_value("Aura");
            match value {
                Ok(v) => v == app_path,
                Err(_) => false,
            }
        }
        Err(_) => false,
    }
}

pub fn set_auto_start_internal(enable: bool, state: &AutoStartState) -> Result<(), String> {
    let app_path = get_app_path().ok_or("Failed to get app path")?;
    
    let key = winreg::RegKey::predef(winreg::enums::HKEY_CURRENT_USER)
        .create_subkey(r"Software\Microsoft\Windows\CurrentVersion\Run")
        .map_err(|e| format!("Failed to open registry key: {}", e))?;
    
    if enable {
        key.0.set_value("Aura", &app_path)
            .map_err(|e| format!("Failed to set registry value: {}", e))?;
    } else {
        let _ = key.0.delete_value("Aura");
    }
    
    {
        let mut enabled = state.enabled.write();
        *enabled = enable;
    }
    
    Ok(())
}

#[tauri::command]
pub fn is_auto_start(state: tauri::State<'_, AutoStartState>) -> bool {
    *state.enabled.read()
}

#[tauri::command]
pub fn set_auto_start(
    enable: bool,
    state: tauri::State<'_, AutoStartState>,
) -> Result<(), String> {
    set_auto_start_internal(enable, &state)
}
