use parking_lot::RwLock;
use regex::Regex;
use reqwest::Client;
use serde::Deserialize;
use std::sync::Arc;
use std::time::{Duration, Instant};
use thiserror::Error;

#[derive(Error, Debug)]
pub enum TranslateError {
    #[error("Failed to fetch parameters: {0}")]
    ParameterFetch(String),
    #[error("Translation request failed: {0}")]
    RequestFailed(String),
    #[error("Failed to parse response: {0}")]
    ParseFailed(String),
    #[error("Network error: {0}")]
    NetworkError(String),
}

#[derive(Debug, Clone)]
struct BingParams {
    ig: String,
    iid: String,
    token: String,
    key: String,
    fetched_at: Instant,
}

#[derive(Clone)]
pub struct BingTranslator {
    client: Client,
    params: Arc<RwLock<Option<BingParams>>>,
    params_ttl: Duration,
}

const BING_TRANSLATOR_URL: &str = "https://cn.bing.com/translator";
const BING_TRANSLATE_URL: &str = "https://cn.bing.com/ttranslatev3";

impl BingTranslator {
    pub fn new() -> Self {
        let client = Client::builder()
            .timeout(Duration::from_secs(30))
            .user_agent("Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/143.0.0.0 Safari/537.36 Edg/143.0.0.0")
            .build()
            .unwrap();

        Self {
            client,
            params: Arc::new(RwLock::new(None)),
            params_ttl: Duration::from_secs(3600),
        }
    }

    fn normalize_language(&self, lang: &str, is_source: bool) -> String {
        match lang {
            "auto" if is_source => "auto-detect".to_string(),
            "en" => "en-GB".to_string(),
            "zh" => "zh-Hans".to_string(),
            other => other.to_string(),
        }
    }

    async fn ensure_valid_params(&self) -> Result<(), TranslateError> {
        let needs_refresh = {
            let params = self.params.read();
            match params.as_ref() {
                None => true,
                Some(p) => p.fetched_at.elapsed() > self.params_ttl,
            }
        };

        if needs_refresh {
            self.refresh_params().await?;
        }

        Ok(())
    }

    async fn refresh_params(&self) -> Result<(), TranslateError> {
        let response = self
            .client
            .get(BING_TRANSLATOR_URL)
            .header("accept", "text/html,application/xhtml+xml,application/xml;q=0.9,*/*;q=0.8")
            .header("accept-language", "zh-CN,zh;q=0.9,en;q=0.8")
            .send()
            .await
            .map_err(|e| TranslateError::NetworkError(e.to_string()))?;

        let html = response
            .text()
            .await
            .map_err(|e| TranslateError::NetworkError(e.to_string()))?;

        let ig = Regex::new(r#""ig"\s*:\s*"([^"]+)""#)
            .unwrap()
            .captures(&html)
            .and_then(|c| c.get(1).map(|m| m.as_str().to_string()))
            .ok_or_else(|| TranslateError::ParameterFetch("IG not found".into()))?;

        let iid = Regex::new(r#"data-iid\s*=\s*"([^"]*translator[^"]*)""#)
            .unwrap()
            .captures(&html)
            .and_then(|c| c.get(1).map(|m| m.as_str().to_string()))
            .or_else(|| {
                Regex::new(r#"data-iid\s*=\s*'([^']*translator[^']*)'"#)
                    .ok()?
                    .captures(&html)
                    .and_then(|c| c.get(1).map(|m| m.as_str().to_string()))
            })
            .unwrap_or_else(|| "translator.5023".to_string());

        let params_regex = Regex::new(r#"params_AbusePreventionHelper\s*=\s*\[\s*(\d+)\s*,\s*"([^"]*)"\s*,\s*(\d+)\s*\]"#).unwrap();
        
        let (key, token) = params_regex
            .captures(&html)
            .map(|c| {
                (
                    c.get(1).map(|m| m.as_str().to_string()),
                    c.get(2).map(|m| m.as_str().to_string()),
                )
            })
            .unwrap_or((None, None));

        let key = key.ok_or_else(|| TranslateError::ParameterFetch("Key not found".into()))?;
        let token = token.ok_or_else(|| TranslateError::ParameterFetch("Token not found".into()))?;

        let mut params = self.params.write();
        *params = Some(BingParams {
            ig,
            iid,
            token,
            key,
            fetched_at: Instant::now(),
        });

        Ok(())
    }

    fn get_params(&self) -> Option<(String, String, String, String)> {
        let params = self.params.read();
        params.as_ref().map(|p| {
            (p.ig.clone(), p.iid.clone(), p.token.clone(), p.key.clone())
        })
    }

    pub async fn translate(&self, text: &str, from_lang: &str, to_lang: &str) -> Result<String, TranslateError> {
        if text.trim().is_empty() {
            return Ok(text.to_string());
        }

        self.ensure_valid_params().await?;

        let (ig, iid, token, key) = self.get_params()
            .ok_or_else(|| TranslateError::ParameterFetch("No params available".into()))?;

        let actual_from = self.normalize_language(from_lang, true);
        let actual_to = self.normalize_language(to_lang, false);

        let url = format!(
            "{}?IG={}&IID={}&SFX=3&ajaxreq=1",
            BING_TRANSLATE_URL, ig, iid
        );

        let form_data = format!(
            "fromLang={}&to={}&text={}&tryFetchingGenderDebiasedTranslations=true&fetchAuxiliaryInfo=true&isMainlineACF=false&token={}&key={}",
            actual_from, actual_to,
            urlencoding::encode(text),
            token, key
        );

        let response = self
            .client
            .post(&url)
            .header("content-type", "application/x-www-form-urlencoded")
            .header("origin", "https://cn.bing.com")
            .header("referer", "https://cn.bing.com/translator")
            .body(form_data)
            .send()
            .await
            .map_err(|e| TranslateError::NetworkError(e.to_string()))?;

        let status = response.status();
        let body = response
            .text()
            .await
            .map_err(|e| TranslateError::NetworkError(e.to_string()))?;

        if status.as_u16() == 205 || status.as_u16() == 400 {
            self.refresh_params().await?;
            return Err(TranslateError::ParameterFetch("Params expired, retry needed".into()));
        }

        self.parse_response(&body)
    }

    fn parse_response(&self, html: &str) -> Result<String, TranslateError> {
        let translation_match = Regex::new(r#"data-translation="([^"]*)""#)
            .unwrap()
            .captures(html)
            .and_then(|c| c.get(1).map(|m| m.as_str().to_string()));

        let json_str = match translation_match {
            Some(s) => html_escape::decode_html_entities(&s).to_string(),
            None => return Err(TranslateError::ParseFailed("No translation data found".into())),
        };

        #[derive(Deserialize)]
        struct TranslationItem {
            translations: Vec<TranslationText>,
        }

        #[derive(Deserialize)]
        struct TranslationText {
            text: String,
        }

        let result: Vec<TranslationItem> = serde_json::from_str(&json_str)
            .map_err(|e| TranslateError::ParseFailed(format!("JSON parse error: {}", e)))?;

        result
            .first()
            .and_then(|item| item.translations.first())
            .map(|t| t.text.clone())
            .ok_or_else(|| TranslateError::ParseFailed("No translation in response".into()))
    }

    pub async fn detect_language(&self, text: &str) -> Result<String, TranslateError> {
        self.translate(text, "auto", "zh").await?;
        Ok("auto".to_string())
    }
}

impl Default for BingTranslator {
    fn default() -> Self {
        Self::new()
    }
}
