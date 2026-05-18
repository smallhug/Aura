use parking_lot::RwLock;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;
use std::sync::Arc;
use tauri::{AppHandle, Emitter, State};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppConfig {
    pub auto_translate: bool,
    pub from_lang: String,
    pub to_lang: String,
    pub auto_start: bool,
    pub show_in_taskbar: bool,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            auto_translate: true,
            from_lang: "auto".to_string(),
            to_lang: "zh".to_string(),
            auto_start: false,
            show_in_taskbar: false,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum BackgroundType {
    Solid,
    Image,
}

impl Default for BackgroundType {
    fn default() -> Self {
        Self::Solid
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppearanceConfig {
    pub background_color: String,
    pub opacity: u8,
    #[serde(default)]
    pub background_type: BackgroundType,
    #[serde(default)]
    pub background_image: Option<String>,
}

impl Default for AppearanceConfig {
    fn default() -> Self {
        Self {
            background_color: "#000000".to_string(),
            opacity: 80,
            background_type: BackgroundType::Solid,
            background_image: None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WindowPosition {
    pub x: i32,
    pub y: i32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WindowState {
    #[serde(default)]
    pub position: Option<WindowPosition>,
    #[serde(default)]
    pub first_run: bool,
}

impl Default for WindowState {
    fn default() -> Self {
        Self {
            position: None,
            first_run: true,
        }
    }
}

pub struct ConfigState {
    pub config: Arc<RwLock<AppConfig>>,
    pub appearance: Arc<RwLock<AppearanceConfig>>,
    pub window_state: Arc<RwLock<WindowState>>,
    pub config_path: PathBuf,
}

impl ConfigState {
    pub fn new() -> Self {
        let config_dir = dirs::config_dir()
            .unwrap_or_else(|| PathBuf::from("."))
            .join("aura");

        if !config_dir.exists() {
            let _ = fs::create_dir_all(&config_dir);
        }

        let config_path = config_dir.join("config.json");
        let appearance_path = config_dir.join("appearance.json");
        let window_state_path = config_dir.join("window_state.json");

        let config = if config_path.exists() {
            fs::read_to_string(&config_path)
                .ok()
                .and_then(|s| serde_json::from_str(&s).ok())
                .unwrap_or_default()
        } else {
            AppConfig::default()
        };

        let appearance = if appearance_path.exists() {
            fs::read_to_string(&appearance_path)
                .ok()
                .and_then(|s| serde_json::from_str(&s).ok())
                .unwrap_or_default()
        } else {
            AppearanceConfig::default()
        };

        let window_state = if window_state_path.exists() {
            fs::read_to_string(&window_state_path)
                .ok()
                .and_then(|s| serde_json::from_str(&s).ok())
                .unwrap_or_default()
        } else {
            WindowState::default()
        };

        Self {
            config: Arc::new(RwLock::new(config)),
            appearance: Arc::new(RwLock::new(appearance)),
            window_state: Arc::new(RwLock::new(window_state)),
            config_path,
        }
    }

    fn save_config(&self) {
        let config = self.config.read();
        if let Ok(json) = serde_json::to_string_pretty(&*config) {
            let _ = fs::write(&self.config_path, json);
        }
    }

    fn save_appearance(&self) {
        let appearance = self.appearance.read();
        let appearance_path = self.config_path.parent().unwrap().join("appearance.json");
        if let Ok(json) = serde_json::to_string_pretty(&*appearance) {
            let _ = fs::write(&appearance_path, json);
        }
    }

    fn save_window_state(&self) {
        let window_state = self.window_state.read();
        let window_state_path = self.config_path.parent().unwrap().join("window_state.json");
        if let Ok(json) = serde_json::to_string_pretty(&*window_state) {
            let _ = fs::write(&window_state_path, json);
        }
    }
}

impl Default for ConfigState {
    fn default() -> Self {
        Self::new()
    }
}

#[tauri::command]
pub fn get_config(state: State<'_, ConfigState>) -> AppConfig {
    state.config.read().clone()
}

#[tauri::command]
pub fn set_config(config: AppConfig, state: State<'_, ConfigState>) -> Result<(), String> {
    {
        let mut current = state.config.write();
        *current = config;
    }
    state.save_config();
    Ok(())
}

#[tauri::command]
pub fn get_appearance(state: State<'_, ConfigState>) -> AppearanceConfig {
    state.appearance.read().clone()
}

#[tauri::command]
pub fn set_appearance(
    appearance: AppearanceConfig,
    app: AppHandle,
    state: State<'_, ConfigState>,
) -> Result<(), String> {
    {
        let mut current = state.appearance.write();
        *current = appearance.clone();
    }
    state.save_appearance();
    
    let _ = app.emit("appearance-changed", &appearance);
    
    Ok(())
}

fn get_mime_type(path: &PathBuf) -> &'static str {
    match path.extension().and_then(|e| e.to_str()) {
        Some("png") => "image/png",
        Some("jpg") | Some("jpeg") => "image/jpeg",
        Some("gif") => "image/gif",
        Some("webp") => "image/webp",
        Some("bmp") => "image/bmp",
        _ => "image/png",
    }
}

#[tauri::command]
pub fn select_background_image(
    app: AppHandle,
    state: State<'_, ConfigState>,
) -> Result<Option<String>, String> {
    use tauri_plugin_dialog::DialogExt;
    
    let file_path = app.dialog()
        .file()
        .add_filter("Image", &["png", "jpg", "jpeg", "gif", "webp", "bmp"])
        .blocking_pick_file();
    
    if let Some(path) = file_path {
        let path_str = path.to_string();
        let source_path = PathBuf::from(&path_str);
        
        let image_data = fs::read(&source_path).map_err(|e| e.to_string())?;
        let mime_type = get_mime_type(&source_path);
        let base64 = base64::Engine::encode(&base64::engine::general_purpose::STANDARD, &image_data);
        let data_url = format!("data:{};base64,{}", mime_type, base64);
        
        {
            let mut appearance = state.appearance.write();
            appearance.background_type = BackgroundType::Image;
            appearance.background_image = Some(data_url.clone());
        }
        state.save_appearance();
        
        let appearance = state.appearance.read().clone();
        let _ = app.emit("appearance-changed", &appearance);
        
        return Ok(Some(data_url));
    }
    
    Ok(None)
}

#[tauri::command]
pub fn clear_background_image(
    app: AppHandle,
    state: State<'_, ConfigState>,
) -> Result<(), String> {
    {
        let mut appearance = state.appearance.write();
        appearance.background_type = BackgroundType::Solid;
        appearance.background_image = None;
    }
    state.save_appearance();
    
    let appearance = state.appearance.read().clone();
    let _ = app.emit("appearance-changed", &appearance);
    
    Ok(())
}

#[tauri::command]
pub fn get_window_position(state: State<'_, ConfigState>) -> Option<WindowPosition> {
    state.window_state.read().position.clone()
}

#[tauri::command]
pub fn save_window_position(
    x: i32,
    y: i32,
    state: State<'_, ConfigState>,
) -> Result<(), String> {
    {
        let mut window_state = state.window_state.write();
        window_state.position = Some(WindowPosition { x, y });
    }
    state.save_window_state();
    Ok(())
}

#[tauri::command]
pub fn mark_first_run_done(state: State<'_, ConfigState>) -> Result<(), String> {
    {
        let mut window_state = state.window_state.write();
        window_state.first_run = false;
    }
    state.save_window_state();
    Ok(())
}

#[tauri::command]
pub fn is_first_run(state: State<'_, ConfigState>) -> bool {
    state.window_state.read().first_run
}

#[tauri::command]
pub fn get_app_data_paths() -> Result<(String, String), String> {
    let config_path = dirs::config_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("aura")
        .to_string_lossy()
        .to_string();
    
    let local_data_path = dirs::data_local_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("aura")
        .to_string_lossy()
        .to_string();
    
    Ok((config_path, local_data_path))
}

#[tauri::command]
pub fn open_path(path: String) -> Result<(), String> {
    #[cfg(target_os = "windows")]
    {
        let output = std::process::Command::new("explorer")
            .arg(&path)
            .spawn()
            .map_err(|e| format!("Failed to open path: {}", e))?
            .wait()
            .map_err(|e| format!("Failed to wait for explorer: {}", e))?;

        if !output.success() {
            return Err(format!("Explorer exited with code: {:?}", output.code()));
        }
    }
    #[cfg(not(target_os = "windows"))]
    {
        let _ = path;
    }
    Ok(())
}
