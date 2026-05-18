import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";

export interface TranslateResult {
  original: string;
  translated: string;
  from_lang: string;
  to_lang: string;
}

export interface AppConfig {
  auto_translate: boolean;
  from_lang: string;
  to_lang: string;
  auto_start: boolean;
  show_in_taskbar: boolean;
}

export type BackgroundType = "solid" | "image";

export interface AppearanceConfig {
  background_color: string;
  opacity: number;
  background_type: BackgroundType;
  background_image: string | null;
}

export interface WindowPosition {
  x: number;
  y: number;
}

export const tauriApi = {
  async translate(text: string, fromLang?: string, toLang?: string): Promise<TranslateResult> {
    return invoke("translate", {
      text,
      fromLang: fromLang || "auto",
      toLang: toLang || "zh",
    });
  },

  async detectLanguage(text: string): Promise<string> {
    return invoke("detect_language", { text });
  },

  async readClipboard(): Promise<{ text: string }> {
    return invoke("read_clipboard");
  },

  async writeClipboard(text: string): Promise<void> {
    return invoke("write_clipboard", { text });
  },

  async getConfig(): Promise<AppConfig> {
    return invoke("get_config");
  },

  async setConfig(config: AppConfig): Promise<void> {
    return invoke("set_config", { config });
  },

  async resizeWindow(width: number, height: number): Promise<void> {
    return invoke("resize_window", { width, height });
  },

  async takeScreenshot(): Promise<void> {
    return invoke("take_screenshot");
  },

  async getAppearance(): Promise<AppearanceConfig> {
    return invoke("get_appearance");
  },

  async setAppearance(appearance: AppearanceConfig): Promise<void> {
    return invoke("set_appearance", { appearance });
  },

  async selectBackgroundImage(): Promise<string | null> {
    return invoke("select_background_image");
  },

  async clearBackgroundImage(): Promise<void> {
    return invoke("clear_background_image");
  },

  async getWindowPosition(): Promise<WindowPosition | null> {
    return invoke("get_window_position");
  },

  async saveWindowPosition(x: number, y: number): Promise<void> {
    return invoke("save_window_position", { x, y });
  },

  async openTranslateWindow(originalText: string, translatedText: string, isTranslating: boolean = false): Promise<void> {
    return invoke("open_translate_window", { originalText, translatedText, isTranslating });
  },

  async closeTranslateWindow(): Promise<void> {
    return invoke("close_translate_window");
  },

  async getPendingTranslateContent(): Promise<{ originalText: string; translatedText: string; isTranslating: boolean } | null> {
    const result = await invoke<[string, string, boolean] | null>("get_pending_translate_content");
    if (result) {
      return { originalText: result[0], translatedText: result[1], isTranslating: result[2] };
    }
    return null;
  },

  onAppearanceChanged(callback: (appearance: AppearanceConfig) => void) {
    return listen<AppearanceConfig>("appearance-changed", (event) => {
      callback(event.payload);
    });
  },

  async isFirstRun(): Promise<boolean> {
    return invoke("is_first_run");
  },

  async markFirstRunDone(): Promise<void> {
    return invoke("mark_first_run_done");
  },

  async getAppDataPaths(): Promise<{ configPath: string; localDataPath: string }> {
    const result = await invoke<[string, string]>("get_app_data_paths");
    return { configPath: result[0], localDataPath: result[1] };
  },

  async openPath(path: string): Promise<void> {
    return invoke("open_path", { path });
  },
};
