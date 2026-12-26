use futures::StreamExt;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::pin::Pin;
use std::sync::Arc;
use tokio_stream::Stream;

use crate::config::Config;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChatMessage {
    pub role: String,
    pub content: String,
}

#[derive(Debug, Clone)]
enum ProviderKind {
    Anthropic,
    Gemini,
    OpenAiCompat { base_url: String },
}

#[derive(Debug, Clone)]
struct ProviderConfig {
    name: String,
    kind: ProviderKind,
    api_key: String,
    model: String,
    max_tokens: u32,
    temperature: f32,
}

#[derive(Clone)]
pub struct LLMRouter {
    client: reqwest::Client,
    providers: Arc<Vec<ProviderConfig>>,
}

pub type TextStream = Pin<Box<dyn Stream<Item = String> + Send>>;

impl LLMRouter {
    pub fn from_config(cfg: &Config) -> Self {
        let mut providers = Vec::new();
        let add = |list: &mut Vec<ProviderConfig>,
                   name: &str,
                   kind: ProviderKind,
                   key: &str,
                   model: &str| {
            list.push(ProviderConfig {
                name: name.to_string(),
                kind,
                api_key: key.to_string(),
                model: model.to_string(),
                max_tokens: cfg.llm_max_tokens,
                temperature: cfg.llm_temperature,
            });
        };

        if !cfg.anthropic_api_key.is_empty() {
            add(&mut providers, "anthropic", ProviderKind::Anthropic, &cfg.anthropic_api_key, &cfg.anthropic_model);
        }
        if !cfg.gemini_api_key.is_empty() {
            add(&mut providers, "gemini", ProviderKind::Gemini, &cfg.gemini_api_key, &cfg.gemini_model);
        }
        if !cfg.deepseek_api_key.is_empty() {
            add(
                &mut providers,
                "deepseek",
                ProviderKind::OpenAiCompat {
                    base_url: "https://api.deepseek.com/v1".into(),
                },
                &cfg.deepseek_api_key,
                &cfg.deepseek_model,
            );
        }
        if !cfg.moonshot_api_key.is_empty() {
            add(
                &mut providers,
                "moonshot",
                ProviderKind::OpenAiCompat {
                    base_url: "https://api.moonshot.cn/v1".into(),
                },
                &cfg.moonshot_api_key,
                &cfg.moonshot_model,
            );
        }
        if !cfg.openai_api_key.is_empty() {
            add(
                &mut providers,
                "openai",
                ProviderKind::OpenAiCompat {
                    base_url: "https://api.openai.com/v1".into(),
                },
                &cfg.openai_api_key,
                &cfg.openai_model,
            );
        }
        if !cfg.ollama_base_url.is_empty() {
            let url = format!("{}/v1", cfg.ollama_base_url.trim_end_matches('/'));
            add(
                &mut providers,
                "ollama",
                ProviderKind::OpenAiCompat { base_url: url },
                "ollama",
                &cfg.ollama_model,
            );
        }

        let names: Vec<&str> = providers.iter().map(|p| p.name.as_str()).collect();
        if names.is_empty() {
            tracing::warn!("no LLM providers configured — running in zero-LLM local mode");
        } else {
            tracing::info!(providers = ?names, "LLM router initialized");
        }

        let client = reqwest::Client::builder()
            .timeout(std::time::Duration::from_secs(90))
            .build()
            .expect("failed to build reqwest client");

        Self {
            client,
            providers: Arc::new(providers),
        }
    }

    pub fn available(&self) -> bool {
        !self.providers.is_empty()
    }

    pub fn provider_names(&self) -> Vec<String> {
        self.providers.iter().map(|p| p.name.clone()).collect()
    }

    pub async fn complete(
        &self,
        system: &str,
        user_message: &str,
        history: &[ChatMessage],
        max_tokens: Option<u32>,
    ) -> Result<String, String> {
        if self.providers.is_empty() {
            return Err("No LLM provider configured".into());
        }
        let mut messages = history.to_vec();
        messages.push(ChatMessage {
            role: "user".into(),
            content: user_message.into(),
        });

        let mut last_err = String::new();
        for p in self.providers.iter() {
            match self.complete_with(p, system, &messages, max_tokens).await {
                Ok(text) => return Ok(text),
                Err(e) => {
                    tracing::warn!(provider = %p.name, error = %e, "LLM provider failed, trying fallback");
                    last_err = e;
                }
            }
        }
        Err(format!("All LLM providers failed: {last_err}"))
    }

    pub async fn complete_json(
        &self,
        system: &str,
        user_message: &str,
        max_tokens: Option<u32>,
    ) -> Option<Value> {
        let raw = self.complete(system, user_message, &[], max_tokens).await.ok()?;
        let cleaned = strip_markdown_fences(&raw);
        serde_json::from_str(cleaned).ok()
    }

    pub async fn stream(
        &self,
        system: &str,
        user_message: &str,
        history: &[ChatMessage],
        max_tokens: Option<u32>,
    ) -> TextStream {
        if self.providers.is_empty() {
            return Box::pin(tokio_stream::empty());
        }
        let mut messages = history.to_vec();
        messages.push(ChatMessage {
            role: "user".into(),
            content: user_message.into(),
        });

        for p in self.providers.iter() {
            match self.stream_with(p, system, &messages, max_tokens).await {
                Ok(s) => return s,
                Err(e) => {
                    tracing::warn!(provider = %p.name, error = %e, "LLM stream failed, trying fallback");
                }
            }
        }
        Box::pin(tokio_stream::empty())
    }

    async fn complete_with(
        &self,
        p: &ProviderConfig,
        system: &str,
        messages: &[ChatMessage],
        max_tokens: Option<u32>,
    ) -> Result<String, String> {
        let max_t = max_tokens.unwrap_or(p.max_tokens);
        match &p.kind {
            ProviderKind::Anthropic => {
                let body = json!({
                    "model": p.model,
                    "max_tokens": max_t,
                    "system": system,
                    "messages": messages,
                });
                let resp = self
                    .client
                    .post("https://api.anthropic.com/v1/messages")
                    .header("x-api-key", &p.api_key)
                    .header("anthropic-version", "2023-06-01")
                    .json(&body)
                    .send()
                    .await
                    .map_err(|e| e.to_string())?;
                if !resp.status().is_success() {
                    return Err(format!("HTTP {}: {}", resp.status(), resp.text().await.unwrap_or_default()));
                }
                let data: Value = resp.json().await.map_err(|e| e.to_string())?;
                data["content"][0]["text"]
                    .as_str()
                    .map(|s| s.to_string())
                    .ok_or_else(|| "Missing text in Anthropic response".into())
            }
            ProviderKind::Gemini => {
                let mut contents = Vec::new();
                if !system.is_empty() {
                    contents.push(json!({"role": "user", "parts": [{"text": format!("[System]\n{system}")}]}));
                    contents.push(json!({"role": "model", "parts": [{"text": "Understood."}]}));
                }
                for m in messages {
                    let role = if m.role == "user" { "user" } else { "model" };
                    contents.push(json!({"role": role, "parts": [{"text": m.content}]}));
                }
                let url = format!(
                    "https://generativelanguage.googleapis.com/v1beta/models/{}:generateContent?key={}",
                    p.model, p.api_key
                );
                let body = json!({
                    "contents": contents,
                    "generationConfig": {
                        "maxOutputTokens": max_t,
                        "temperature": p.temperature
                    }
                });
                let resp = self.client.post(&url).json(&body).send().await.map_err(|e| e.to_string())?;
                if !resp.status().is_success() {
                    return Err(format!("HTTP {}: {}", resp.status(), resp.text().await.unwrap_or_default()));
                }
                let data: Value = resp.json().await.map_err(|e| e.to_string())?;
                data["candidates"][0]["content"]["parts"][0]["text"]
                    .as_str()
                    .map(|s| s.to_string())
                    .ok_or_else(|| "Missing text in Gemini response".into())
            }
            ProviderKind::OpenAiCompat { base_url } => {
                let mut api_msgs = Vec::new();
                if !system.is_empty() {
                    api_msgs.push(json!({"role": "system", "content": system}));
                }
                for m in messages {
                    api_msgs.push(json!({"role": m.role, "content": m.content}));
                }
                let url = format!("{base_url}/chat/completions");
                let body = json!({
                    "model": p.model,
                    "messages": api_msgs,
                    "max_tokens": max_t,
                    "temperature": p.temperature,
                });
                let resp = self
                    .client
                    .post(&url)
                    .bearer_auth(&p.api_key)
                    .json(&body)
                    .send()
                    .await
                    .map_err(|e| e.to_string())?;
                if !resp.status().is_success() {
                    return Err(format!("HTTP {}: {}", resp.status(), resp.text().await.unwrap_or_default()));
                }
                let data: Value = resp.json().await.map_err(|e| e.to_string())?;
                data["choices"][0]["message"]["content"]
                    .as_str()
                    .map(|s| s.to_string())
                    .ok_or_else(|| "Missing content in OpenAI-compat response".into())
            }
        }
    }

    async fn stream_with(
        &self,
        p: &ProviderConfig,
        system: &str,
        messages: &[ChatMessage],
        max_tokens: Option<u32>,
    ) -> Result<TextStream, String> {
        let max_t = max_tokens.unwrap_or(p.max_tokens);
        match &p.kind {
            ProviderKind::Anthropic => {
                let body = json!({
                    "model": p.model,
                    "max_tokens": max_t,
                    "system": system,
                    "messages": messages,
                    "stream": true,
                });
                let resp = self
                    .client
                    .post("https://api.anthropic.com/v1/messages")
                    .header("x-api-key", &p.api_key)
                    .header("anthropic-version", "2023-06-01")
                    .json(&body)
                    .send()
                    .await
                    .map_err(|e| e.to_string())?;
                if !resp.status().is_success() {
                    return Err(format!("HTTP {}", resp.status()));
                }
                Ok(parse_sse_stream(resp, SseFormat::Anthropic))
            }
            ProviderKind::OpenAiCompat { base_url } => {
                let mut api_msgs = Vec::new();
                if !system.is_empty() {
                    api_msgs.push(json!({"role": "system", "content": system}));
                }
                for m in messages {
                    api_msgs.push(json!({"role": m.role, "content": m.content}));
                }
                let url = format!("{base_url}/chat/completions");
                let body = json!({
                    "model": p.model,
                    "messages": api_msgs,
                    "max_tokens": max_t,
                    "temperature": p.temperature,
                    "stream": true,
                });
                let resp = self
                    .client
                    .post(&url)
                    .bearer_auth(&p.api_key)
                    .json(&body)
                    .send()
                    .await
                    .map_err(|e| e.to_string())?;
                if !resp.status().is_success() {
                    return Err(format!("HTTP {}", resp.status()));
                }
                Ok(parse_sse_stream(resp, SseFormat::OpenAi))
            }
            ProviderKind::Gemini => {
                // Non-streaming fallback chunked cleanly for Gemini
                let text = self.complete_with(p, system, messages, max_tokens).await?;
                let words: Vec<String> = text.split_inclusive(' ').map(|s| s.to_string()).collect();
                Ok(Box::pin(tokio_stream::iter(words)))
            }
        }
    }
}

enum SseFormat {
    Anthropic,
    OpenAi,
}

fn parse_sse_stream(resp: reqwest::Response, fmt: SseFormat) -> TextStream {
    let mut byte_stream = resp.bytes_stream();
    Box::pin(async_stream::stream! {
        let mut buf = String::new();
        while let Some(Ok(bytes)) = byte_stream.next().await {
            buf.push_str(&String::from_utf8_lossy(&bytes));
            while let Some(pos) = buf.find('\n') {
                let line = buf[..pos].trim().to_string();
                buf.drain(..=pos);
                if let Some(payload) = line.strip_prefix("data: ") {
                    if payload == "[DONE]" {
                        return;
                    }
                    if let Ok(val) = serde_json::from_str::<Value>(payload) {
                        let text = match fmt {
                            SseFormat::Anthropic => val["delta"]["text"].as_str(),
                            SseFormat::OpenAi => val["choices"][0]["delta"]["content"].as_str(),
                        };
                        if let Some(t) = text {
                            if !t.is_empty() {
                                yield t.to_string();
                            }
                        }
                    }
                }
            }
        }
    })
}

fn strip_markdown_fences(raw: &str) -> &str {
    let trimmed = raw.trim();
    if let Some(rest) = trimmed.strip_prefix("```json") {
        rest.trim().strip_suffix("```").unwrap_or(rest).trim()
    } else if let Some(rest) = trimmed.strip_prefix("```") {
        rest.trim().strip_suffix("```").unwrap_or(rest).trim()
    } else {
        trimmed
    }
}
