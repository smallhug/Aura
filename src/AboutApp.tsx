import { useEffect, useState } from "react";
import { openUrl } from "@tauri-apps/plugin-opener";
import { tauriApi } from "./services/tauriApi";

function AboutApp() {
  const [paths, setPaths] = useState<{ configPath: string; localDataPath: string } | null>(null);

  useEffect(() => {
    const init = async () => {
      const paths = await tauriApi.getAppDataPaths();
      setPaths(paths);
      await tauriApi.markFirstRunDone();
    };
    init();
  }, []);

  const openConfigPath = () => {
    if (paths) {
      tauriApi.openPath(paths.configPath);
    }
  };

  const openLocalDataPath = () => {
    if (paths) {
      tauriApi.openPath(paths.localDataPath);
    }
  };

  return (
    <div className="w-screen h-screen bg-gradient-to-br from-gray-50 to-gray-100 flex items-center justify-center p-8">
      <div className="max-w-sm w-full bg-white rounded-2xl shadow-lg p-8 text-center space-y-6">
        <div className="space-y-2">
          <h1 className="text-3xl font-bold text-gray-800 tracking-tight">Aura</h1>
          <p className="text-sm text-gray-400">版本 0.1.0</p>
        </div>

        <div className="space-y-1">
          <p className="text-gray-500 text-sm leading-relaxed">
            简洁高效的桌面小工具
          </p>
          <p className="text-xs text-gray-400">
            剪贴板翻译 · Windows 截图
          </p>
        </div>

        {paths && (
          <div className="bg-gray-50 rounded-xl p-4 space-y-2">
            <p className="text-xs font-medium text-gray-500">存储路径</p>
            <div className="space-y-1">
              <div className="flex justify-center items-center text-xs">
                <span className="text-gray-400 mr-2">配置：</span>
                <button
                  onClick={openConfigPath}
                  className="text-blue-500 hover:text-blue-600 underline break-all text-left"
                >
                  {paths.configPath}
                </button>
              </div>
              <div className="flex justify-center items-center text-xs">
                <span className="text-gray-400 mr-2">缓存：</span>
                <button
                  onClick={openLocalDataPath}
                  className="text-blue-500 hover:text-blue-600 underline break-all text-left"
                >
                  {paths.localDataPath}
                </button>
              </div>
            </div>
          </div>
        )}

        <div className="pt-4 border-t border-gray-100">
          <p className="text-sm text-gray-600 mb-3">作者：smallhug</p>
          <button
            onClick={() => openUrl("https://github.com/smallhug")}
            className="text-sm text-blue-500 hover:text-blue-600 transition-colors"
          >
            GitHub →
          </button>
        </div>
      </div>
    </div>
  );
}

export default AboutApp;
