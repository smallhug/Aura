use chrono::{DateTime, Utc};
use lru::LruCache;
use parking_lot::RwLock;
use sha2::{Digest, Sha256};
use std::fs;
use std::num::NonZeroUsize;
use std::path::PathBuf;
use std::sync::Arc;

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct CacheEntry {
    pub text: String,
    pub from_lang: String,
    pub to_lang: String,
    pub translation: String,
    pub timestamp: DateTime<Utc>,
}

pub struct TranslationCache {
    memory_cache: Arc<RwLock<LruCache<String, String>>>,
    cache_dir: PathBuf,
    max_age_hours: i64,
}

impl TranslationCache {
    pub fn new() -> Self {
        let cache_dir = dirs::cache_dir()
            .unwrap_or_else(|| PathBuf::from("."))
            .join("aura")
            .join("translation_cache");

        if !cache_dir.exists() {
            let _ = fs::create_dir_all(&cache_dir);
        }

        Self {
            memory_cache: Arc::new(RwLock::new(LruCache::new(NonZeroUsize::new(1000).unwrap()))),
            cache_dir,
            max_age_hours: 24,
        }
    }

    fn generate_key(&self, text: &str, from_lang: &str, to_lang: &str) -> String {
        let key_string = format!("{}|{}|{}", from_lang, to_lang, text);
        let mut hasher = Sha256::new();
        hasher.update(key_string.as_bytes());
        format!("{:x}", hasher.finalize())
    }

    fn get_cache_file_path(&self, key: &str) -> PathBuf {
        self.cache_dir.join(format!("{}.json", key))
    }

    pub fn get(&self, text: &str, from_lang: &str, to_lang: &str) -> Option<String> {
        let key = self.generate_key(text, from_lang, to_lang);

        if let Some(cached) = self.memory_cache.write().get(&key) {
            return Some(cached.clone());
        }

        let cache_file = self.get_cache_file_path(&key);
        if cache_file.exists() {
            if let Ok(content) = fs::read_to_string(&cache_file) {
                if let Ok(entry) = serde_json::from_str::<CacheEntry>(&content) {
                    let now = Utc::now();
                    let age = (now - entry.timestamp).num_hours();
                    if age < self.max_age_hours {
                        self.memory_cache.write().put(key, entry.translation.clone());
                        return Some(entry.translation);
                    } else {
                        let _ = fs::remove_file(&cache_file);
                    }
                }
            }
        }

        None
    }

    pub fn store(&self, text: &str, from_lang: &str, to_lang: &str, translation: &str) {
        let key = self.generate_key(text, from_lang, to_lang);

        self.memory_cache
            .write()
            .put(key.clone(), translation.to_string());

        let entry = CacheEntry {
            text: text.to_string(),
            from_lang: from_lang.to_string(),
            to_lang: to_lang.to_string(),
            translation: translation.to_string(),
            timestamp: Utc::now(),
        };

        let cache_file = self.get_cache_file_path(&key);
        if let Ok(json) = serde_json::to_string_pretty(&entry) {
            let _ = fs::write(&cache_file, json);
        }
    }

    pub fn clear(&self) {
        self.memory_cache.write().clear();

        if self.cache_dir.exists() {
            if let Ok(entries) = fs::read_dir(&self.cache_dir) {
                for entry in entries.flatten() {
                    let _ = fs::remove_file(entry.path());
                }
            }
        }
    }

    pub fn get_cache_size(&self) -> usize {
        if self.cache_dir.exists() {
            fs::read_dir(&self.cache_dir)
                .map(|entries| entries.count())
                .unwrap_or(0)
        } else {
            0
        }
    }
}

impl Default for TranslationCache {
    fn default() -> Self {
        Self::new()
    }
}
