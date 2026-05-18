use serde::{Deserialize, Serialize};
use tauri::State;

use crate::services::{BingTranslator, TranslationCache, split_text, merge_translations};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TranslateResult {
    pub original: String,
    pub translated: String,
    pub from_lang: String,
    pub to_lang: String,
}

pub struct TranslatorState {
    pub translator: BingTranslator,
    pub cache: TranslationCache,
}

impl Default for TranslatorState {
    fn default() -> Self {
        Self {
            translator: BingTranslator::new(),
            cache: TranslationCache::new(),
        }
    }
}

#[tauri::command]
pub async fn translate(
    text: String,
    from_lang: Option<String>,
    to_lang: Option<String>,
    state: State<'_, TranslatorState>,
) -> Result<TranslateResult, String> {
    let from = from_lang.unwrap_or_else(|| "auto".to_string());
    let to = to_lang.unwrap_or_else(|| "zh".to_string());

    if text.trim().is_empty() {
        return Ok(TranslateResult {
            original: text.clone(),
            translated: text,
            from_lang: from,
            to_lang: to,
        });
    }

    if let Some(cached) = state.cache.get(&text, &from, &to) {
        return Ok(TranslateResult {
            original: text.clone(),
            translated: cached,
            from_lang: from,
            to_lang: to,
        });
    }

    let chunks = split_text(&text);
    let mut translated_chunks = Vec::new();

    let translator = state.translator.clone();
    for chunk in chunks {
        match translator.translate(&chunk, &from, &to).await {
            Ok(translated) => translated_chunks.push(translated),
            Err(e) => {
                tracing::error!("Translation error: {}", e);
                translated_chunks.push(chunk);
            }
        }
    }

    let result = merge_translations(&translated_chunks);

    if result != text {
        state.cache.store(&text, &from, &to, &result);
    }

    Ok(TranslateResult {
        original: text,
        translated: result,
        from_lang: from,
        to_lang: to,
    })
}

#[tauri::command]
pub async fn detect_language(
    text: String,
    state: State<'_, TranslatorState>,
) -> Result<String, String> {
    let translator = state.translator.clone();
    translator
        .detect_language(&text)
        .await
        .map_err(|e| e.to_string())
}
