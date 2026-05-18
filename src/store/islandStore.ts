import { create } from "zustand";
import { TranslateResult, AppConfig, AppearanceConfig, tauriApi } from "../services/tauriApi";

type IslandState = "collapsed" | "split" | "expanded";

const WINDOW_SIZES = {
  collapsed: { width: 170, height: 70 },
  split: { width: 170, height: 70 },
  expanded: { width: 400, height: 320 },
};

interface IslandStore {
  state: IslandState;
  originalText: string;
  translatedText: string;
  isTranslating: boolean;
  error: string | null;
  config: AppConfig;
  appearance: AppearanceConfig;

  setState: (state: IslandState) => Promise<void>;
  setSplit: () => Promise<void>;
  setCollapsed: () => Promise<void>;
  setOriginalText: (text: string) => void;
  translateClipboard: () => Promise<void>;
  copyTranslation: () => Promise<void>;
  loadConfig: () => Promise<void>;
  loadAppearance: () => Promise<void>;
  updateAppearance: (appearance: AppearanceConfig) => void;
  updateConfig: (config: Partial<AppConfig>) => Promise<void>;
  clearError: () => void;
}

export const useIslandStore = create<IslandStore>((set, get) => ({
  state: "collapsed",
  originalText: "",
  translatedText: "",
  isTranslating: false,
  error: null,
  config: {
    auto_translate: true,
    from_lang: "auto",
    to_lang: "zh",
    auto_start: false,
    show_in_taskbar: false,
  },
  appearance: {
    background_color: "#000000",
    opacity: 80,
    background_type: "solid",
    background_image: null,
  },

  setState: async (state) => {
    set({ state });
    const size = WINDOW_SIZES[state];
    await tauriApi.resizeWindow(size.width, size.height);
  },

  setSplit: async () => {
    set({ state: "split" });
    const size = WINDOW_SIZES.split;
    await tauriApi.resizeWindow(size.width, size.height);
  },

  setCollapsed: async () => {
    set({ state: "collapsed", error: null });
    const size = WINDOW_SIZES.collapsed;
    await tauriApi.resizeWindow(size.width, size.height);
  },

  setOriginalText: (text) => set({ originalText: text }),

  translateClipboard: async () => {
    set({ isTranslating: true, error: null, originalText: "", translatedText: "" });

    try {
      const { text } = await tauriApi.readClipboard();

      set({ state: "collapsed" });
      await tauriApi.resizeWindow(WINDOW_SIZES.collapsed.width, WINDOW_SIZES.collapsed.height);

      if (text?.trim()) {
        await tauriApi.openTranslateWindow(text, "", true);

        const config = get().config;
        const result: TranslateResult = await tauriApi.translate(
          text,
          config.from_lang,
          config.to_lang
        );

        set({
          originalText: text,
          translatedText: result.translated,
          isTranslating: false,
        });

        await tauriApi.openTranslateWindow(text, result.translated, false);
      } else {
        set({ isTranslating: false });
        await tauriApi.openTranslateWindow("", "", false);
      }
    } catch (e) {
      set({
        error: e instanceof Error ? e.message : String(e),
        isTranslating: false,
      });
      await tauriApi.openTranslateWindow("", "", false);
    }
  },

  copyTranslation: async () => {
    const translatedText = get().translatedText;
    if (translatedText) {
      await tauriApi.writeClipboard(translatedText);
    }
  },

  loadConfig: async () => {
    try {
      const config = await tauriApi.getConfig();
      set({ config });
    } catch (e) {
      console.error("Failed to load config:", e);
    }
  },

  loadAppearance: async () => {
    try {
      const appearance = await tauriApi.getAppearance();
      set({ appearance });
    } catch (e) {
      console.error("Failed to load appearance:", e);
    }
  },

  updateAppearance: (appearance: AppearanceConfig) => {
    set({ appearance });
  },

  updateConfig: async (updates) => {
    const newConfig = { ...get().config, ...updates };
    set({ config: newConfig });
    try {
      await tauriApi.setConfig(newConfig);
    } catch (e) {
      console.error("Failed to save config:", e);
    }
  },

  clearError: () => set({ error: null }),
}));

export const setupAppearanceListener = async () => {
  const unlisten = await tauriApi.onAppearanceChanged((appearance) => {
    useIslandStore.getState().updateAppearance(appearance);
  });
  return unlisten;
};
