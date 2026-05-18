import { useEffect } from "react";
import { Island } from "./components/Island/Island";
import { useIslandStore, setupAppearanceListener } from "./store/islandStore";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { tauriApi } from "./services/tauriApi";

function App() {
  const { loadConfig, loadAppearance } = useIslandStore();

  useEffect(() => {
    loadConfig();
    loadAppearance();

    let unlistenAppearance: (() => void) | undefined;

    const setupListener = async () => {
      unlistenAppearance = await setupAppearanceListener();
    };
    setupListener();

    return () => {
      unlistenAppearance?.();
    };
  }, [loadConfig, loadAppearance]);

  useEffect(() => {
    let saveTimeout: ReturnType<typeof setTimeout> | null = null;
    let unlistenMove: (() => void) | undefined;

    const setupMoveListener = async () => {
      const window = getCurrentWindow();

      unlistenMove = await window.onMoved((event) => {
        if (saveTimeout) {
          clearTimeout(saveTimeout);
        }
        saveTimeout = setTimeout(() => {
          tauriApi.saveWindowPosition(event.payload.x, event.payload.y).catch(console.error);
        }, 500);
      });
    };

    setupMoveListener();

    return () => {
      unlistenMove?.();
      if (saveTimeout) {
        clearTimeout(saveTimeout);
      }
    };
  }, []);

  return (
    <div className="w-screen h-screen bg-transparent overflow-hidden select-none">
      <Island />
    </div>
  );
}

export default App;
