pub mod autostart;
pub mod clipboard;
pub mod config;
pub mod translate;
pub mod window;

pub use autostart::{is_auto_start, set_auto_start, set_auto_start_internal, AutoStartState};
pub use clipboard::{read_clipboard, write_clipboard};
pub use config::{get_appearance, get_config, set_appearance, set_config, AppConfig, AppearanceConfig, ConfigState, is_first_run, mark_first_run_done, get_app_data_paths, open_path};
pub use translate::{detect_language, translate, TranslatorState};
pub use window::{center_window, resize_window, take_screenshot};
