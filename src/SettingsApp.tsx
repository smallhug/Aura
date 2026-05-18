import { useEffect, useState } from "react";
import { tauriApi, AppearanceConfig, BackgroundType, AppConfig } from "./services/tauriApi";

function SettingsApp() {
  const [appearance, setAppearance] = useState<AppearanceConfig>({
    background_color: "#000000",
    opacity: 80,
    background_type: "solid",
    background_image: null,
  });
  const [config, setConfig] = useState<AppConfig>({
    auto_translate: true,
    from_lang: "auto",
    to_lang: "zh",
    auto_start: false,
    show_in_taskbar: false,
  });
  const [loading, setLoading] = useState(true);

  useEffect(() => {
    loadSettings();
  }, []);

  const loadSettings = async () => {
    try {
      const [appearanceConfig, appConfig] = await Promise.all([
        tauriApi.getAppearance(),
        tauriApi.getConfig(),
      ]);
      setAppearance(appearanceConfig);
      setConfig(appConfig);
    } catch (e) {
      console.error("Failed to load settings:", e);
    } finally {
      setLoading(false);
    }
  };

  const handleColorChange = async (color: string) => {
    const newAppearance = { ...appearance, background_color: color };
    setAppearance(newAppearance);
    await tauriApi.setAppearance(newAppearance);
  };

  const handleOpacityChange = async (opacity: number) => {
    const newAppearance = { ...appearance, opacity };
    setAppearance(newAppearance);
    await tauriApi.setAppearance(newAppearance);
  };

  const handleBackgroundTypeChange = async (type: BackgroundType) => {
    const newAppearance = { ...appearance, background_type: type };
    setAppearance(newAppearance);
    await tauriApi.setAppearance(newAppearance);
  };

  const handleSelectImage = async () => {
    try {
      const result = await tauriApi.selectBackgroundImage();
      if (result) {
        setAppearance((prev) => ({
          ...prev,
          background_type: "image",
          background_image: result,
        }));
      }
    } catch (e) {
      console.error("Failed to select image:", e);
    }
  };

  const handleClearImage = async () => {
    try {
      await tauriApi.clearBackgroundImage();
      setAppearance((prev) => ({
        ...prev,
        background_type: "solid",
        background_image: null,
      }));
    } catch (e) {
      console.error("Failed to clear image:", e);
    }
  };

  const handleLanguageChange = async (toLang: string) => {
    const newConfig = { ...config, to_lang: toLang };
    setConfig(newConfig);
    await tauriApi.setConfig(newConfig);
  };

  if (loading) {
    return (
      <div className="w-screen h-screen flex items-center justify-center bg-gray-100">
        <div className="text-gray-500">加载中...</div>
      </div>
    );
  }

  return (
    <div className="w-screen h-screen bg-gray-100 p-4">
      <div className="max-w-sm mx-auto space-y-4">
        <div className="flex items-center gap-2">
          <label className="text-gray-700 text-sm font-medium shrink-0">背景类型</label>
          <button
            onClick={() => handleBackgroundTypeChange("solid")}
            className={`py-1.5 px-3 rounded-lg text-sm font-medium transition-all ${
              appearance.background_type === "solid"
                ? "bg-blue-500 text-white"
                : "bg-white text-gray-600 hover:bg-gray-50 border border-gray-200"
            }`}
          >
            纯色
          </button>
          <button
            onClick={() => handleBackgroundTypeChange("image")}
            className={`py-1.5 px-3 rounded-lg text-sm font-medium transition-all ${
              appearance.background_type === "image"
                ? "bg-blue-500 text-white"
                : "bg-white text-gray-600 hover:bg-gray-50 border border-gray-200"
            }`}
          >
            图片
          </button>
          <select
            value={config.to_lang}
            onChange={(e) => handleLanguageChange(e.target.value)}
            className="py-1.5 px-3 rounded-lg text-sm font-medium bg-white text-gray-600 border border-gray-200 outline-none focus:border-blue-500 cursor-pointer"
          >
            <option value="zh">中文</option>
            <option value="en">英文</option>
          </select>
        </div>

        {appearance.background_type === "solid" && (
          <>
            <div className="flex items-center gap-3">
              <label className="text-gray-700 text-sm font-medium shrink-0">背景颜色</label>
              <input
                type="color"
                value={appearance.background_color}
                onChange={(e) => handleColorChange(e.target.value)}
                className="w-8 h-8 rounded cursor-pointer border border-gray-200"
              />
              <input
                type="text"
                value={appearance.background_color}
                onChange={(e) => handleColorChange(e.target.value)}
                className="w-24 bg-white rounded px-2 py-1 text-gray-800 text-sm border border-gray-200 focus:border-blue-500 outline-none"
                placeholder="#000000"
              />
            </div>

            <div className="flex items-center gap-3 flex-wrap">
              <label className="text-gray-700 text-sm font-medium shrink-0">预设颜色</label>
              <div className="flex items-center gap-2">
                {["#000000", "#1a1a2e", "#2d3436", "#0e4d92", "#1e3a5f", "#2c3e50", "#34495e", "#614385"].map((color) => (
                  <button
                    key={color}
                    onClick={() => handleColorChange(color)}
                    className={`w-7 h-7 rounded border-2 transition-all ${
                      appearance.background_color === color
                        ? "border-blue-500 scale-110"
                        : "border-gray-200 hover:border-gray-400"
                    }`}
                    style={{ backgroundColor: color }}
                  />
                ))}
              </div>
            </div>
          </>
        )}

        {appearance.background_type === "image" && (
          <div className="space-y-2">
            <div className="flex items-center gap-2">
              <label className="text-gray-700 text-sm font-medium shrink-0">背景图片</label>
              <button
                onClick={handleSelectImage}
                className="py-1.5 px-3 rounded-lg bg-white hover:bg-gray-100 text-gray-700 text-sm font-medium transition-colors border border-gray-200"
              >
                选择图片
              </button>
              {appearance.background_image && (
                <button
                  onClick={handleClearImage}
                  className="py-1.5 px-3 rounded-lg bg-red-500 hover:bg-red-600 text-white text-sm font-medium transition-colors"
                >
                  清除
                </button>
              )}
            </div>
            {appearance.background_image && (
              <div className="rounded-lg overflow-hidden border border-gray-200 bg-gray-50">
                <div className="w-full aspect-[8/3] relative">
                  <img
                    src={appearance.background_image}
                    alt="Background preview"
                    className="w-full h-full object-cover"
                  />
                </div>
                <div className="px-2 py-1 text-xs text-gray-500 text-center">
                  预览比例 8:3
                </div>
              </div>
            )}
          </div>
        )}

        <div className="flex items-center gap-2">
          <label className="text-gray-700 text-sm font-medium shrink-0">透明度</label>
          <input
            type="range"
            min="0"
            max="100"
            value={appearance.opacity}
            onChange={(e) => handleOpacityChange(parseInt(e.target.value))}
            className="flex-1 h-2 bg-gray-200 rounded-lg appearance-none cursor-pointer"
          />
          <span className="text-gray-500 text-sm w-10 text-right">{appearance.opacity}%</span>
        </div>
      </div>
    </div>
  );
}

export default SettingsApp;
