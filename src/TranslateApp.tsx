import { useEffect, useState } from "react";
import { tauriApi } from "./services/tauriApi";
import { listen } from "@tauri-apps/api/event";

interface TranslatePayload {
  originalText: string;
  translatedText: string;
  isTranslating?: boolean;
}

function TranslateApp() {
  const [originalText, setOriginalText] = useState("");
  const [translatedText, setTranslatedText] = useState("");
  const [isTranslating, setIsTranslating] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [copied, setCopied] = useState(false);

  useEffect(() => {
    setupListeners();
  }, []);

  const copyToClipboard = async (text: string) => {
    await tauriApi.writeClipboard(text);
    setCopied(true);
    setTimeout(() => setCopied(false), 2000);
  };

  const setupListeners = async () => {
    await listen<TranslatePayload>("translate-content", (event) => {
      const { originalText, translatedText, isTranslating } = event.payload;
      setOriginalText(originalText);
      setTranslatedText(translatedText);
      if (isTranslating !== undefined) {
        setIsTranslating(isTranslating);
      } else {
        setIsTranslating(false);
      }
      if (translatedText && !isTranslating) {
        copyToClipboard(translatedText).catch(console.error);
      }
    });
    
    const pending = await tauriApi.getPendingTranslateContent();
    if (pending) {
      setOriginalText(pending.originalText);
      setTranslatedText(pending.translatedText);
      setIsTranslating(pending.isTranslating);
      if (pending.translatedText && !pending.isTranslating) {
        copyToClipboard(pending.translatedText).catch(console.error);
      }
    }
  };

  const handleReTranslate = async () => {
    if (!originalText.trim()) return;
    setIsTranslating(true);
    setError(null);
    setCopied(false);
    try {
      const config = await tauriApi.getConfig();
      const result = await tauriApi.translate(originalText, config.from_lang, config.to_lang);
      setTranslatedText(result.translated);
      if (result.translated) {
        await copyToClipboard(result.translated);
      }
    } catch (e) {
      setError(e instanceof Error ? e.message : String(e));
    } finally {
      setIsTranslating(false);
    }
  };

  return (
    <div className="w-screen h-screen bg-gray-100 flex flex-col">
      <div className="flex-1 flex flex-col overflow-hidden p-4 gap-3">
        <div className="flex-1 flex flex-col gap-2 min-h-0">
          <label className="text-gray-600 text-sm font-medium">原文</label>
          <textarea
            className="flex-1 bg-white rounded-lg p-3 text-gray-800 text-sm resize-none outline-none border border-gray-200 focus:border-blue-500 transition-colors scrollbar-hide min-h-0"
            value={originalText}
            onChange={(e) => setOriginalText(e.target.value)}
            placeholder="输入或粘贴文本..."
          />
        </div>

        <div className="flex-1 flex flex-col gap-2 min-h-0">
          <label className="text-gray-600 text-sm font-medium">译文</label>
          <textarea
            className="flex-1 bg-white rounded-lg p-3 text-gray-800 text-sm resize-none outline-none border border-gray-200 scrollbar-hide min-h-0"
            value={error || translatedText || "翻译结果将显示在这里"}
            readOnly
            style={{ color: error ? "#ef4444" : translatedText ? "#1f2937" : "#9ca3af" }}
          />
        </div>
      </div>

      <div className="flex items-center justify-end gap-2 px-4 py-3 bg-gray-50 border-t border-gray-200">
        {isTranslating ? (
          <span className="text-gray-500 text-sm animate-pulse">翻译中...</span>
        ) : copied ? (
          <span className="text-green-600 text-sm">译文已复制</span>
        ) : null}
        <button
          className="px-4 py-2 rounded-lg bg-white text-gray-600 text-sm hover:bg-gray-50 transition-colors disabled:opacity-50 border border-gray-200"
          onClick={handleReTranslate}
          disabled={isTranslating || !originalText.trim()}
        >
          重新翻译
        </button>
      </div>
    </div>
  );
}

export default TranslateApp;
