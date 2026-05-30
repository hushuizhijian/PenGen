use async_trait::async_trait;
use futures::StreamExt;
use pengen_domain::traits::llm_service::{
    LlmRequest, LlmService, LlmStreamChunk,
};
use tokio_stream::Stream;

/// OpenAI 兼容协议的 LLM 适配器
pub struct OpenAiAdapter {
    client: reqwest::Client,
    api_key: String,
    base_url: String,
    chat_model: String,
    embed_url: String,
    embedding_model: String,
}

impl OpenAiAdapter {
    pub fn new(
        api_key: String,
        base_url: String,
        chat_model: &str,
        embedding_model: &str,
    ) -> Self {
        let embed_url = if base_url.ends_with("/v1") {
            format!("{}/embeddings", base_url)
        } else {
            format!("{}/v1/embeddings", base_url)
        };

        Self {
            client: reqwest::Client::new(),
            api_key,
            base_url,
            chat_model: chat_model.to_string(),
            embed_url,
            embedding_model: embedding_model.to_string(),
        }
    }
}

#[async_trait]
impl LlmService for OpenAiAdapter {
    async fn stream_generate(
        &self,
        request: LlmRequest,
    ) -> anyhow::Result<Box<dyn Stream<Item = anyhow::Result<LlmStreamChunk>> + Send + Unpin>>
    {
        let chat_url = if self.base_url.ends_with("/v1") {
            format!("{}/chat/completions", self.base_url)
        } else {
            format!("{}/v1/chat/completions", self.base_url)
        };

        let body = serde_json::json!({
            "model": self.chat_model,
            "messages": request.messages.iter().map(|m| {
                serde_json::json!({
                    "role": m.role,
                    "content": m.content,
                })
            }).collect::<Vec<_>>(),
            "temperature": request.temperature.unwrap_or(0.7),
            "max_tokens": request.max_tokens.unwrap_or(4096),
            "stream": true,
        });

        let resp = self
            .client
            .post(&chat_url)
            .header("Authorization", format!("Bearer {}", self.api_key))
            .json(&body)
            .send()
            .await?;

        if !resp.status().is_success() {
            let status = resp.status();
            let text = resp.text().await.unwrap_or_default();
            anyhow::bail!("LLM 请求失败 ({}): {}", status, text);
        }

        let stream = resp.bytes_stream().flat_map(|chunk| {
            match chunk {
                Ok(bytes) => {
                    let text = String::from_utf8_lossy(&bytes);
                    match parse_sse_chunk(&text) {
                        Ok(chunks) => {
                            let items: Vec<anyhow::Result<LlmStreamChunk>> =
                                chunks.into_iter().map(Ok).collect();
                            futures::stream::iter(items)
                        }
                        Err(e) => futures::stream::iter(vec![Err(e)]),
                    }
                }
                Err(e) => futures::stream::iter(vec![Err(anyhow::anyhow!("{}", e))]),
            }
        }).boxed();

        Ok(Box::new(stream))
    }

    async fn generate(&self, request: LlmRequest) -> anyhow::Result<String> {
        let chat_url = if self.base_url.ends_with("/v1") {
            format!("{}/chat/completions", self.base_url)
        } else {
            format!("{}/v1/chat/completions", self.base_url)
        };

        let body = serde_json::json!({
            "model": self.chat_model,
            "messages": request.messages.iter().map(|m| {
                serde_json::json!({
                    "role": m.role,
                    "content": m.content,
                })
            }).collect::<Vec<_>>(),
            "temperature": request.temperature.unwrap_or(0.7),
            "max_tokens": request.max_tokens.unwrap_or(4096),
            "stream": false,
        });

        let resp = self
            .client
            .post(&chat_url)
            .header("Authorization", format!("Bearer {}", self.api_key))
            .json(&body)
            .send()
            .await?;

        let status = resp.status();
        let json: serde_json::Value = resp.json().await?;

        if !status.is_success() {
            anyhow::bail!("LLM 请求失败 ({}): {}", status, json);
        }

        json["choices"][0]["message"]["content"]
            .as_str()
            .map(|s| s.to_string())
            .ok_or_else(|| anyhow::anyhow!("LLM 响应格式异常"))
    }

    async fn embed(&self, text: &str) -> anyhow::Result<Vec<f32>> {
        let body = serde_json::json!({
            "model": self.embedding_model,
            "input": text,
        });

        let resp = self
            .client
            .post(&self.embed_url)
            .header("Authorization", format!("Bearer {}", self.api_key))
            .json(&body)
            .send()
            .await?;

        let status = resp.status();
        let json: serde_json::Value = resp.json().await?;

        if !status.is_success() {
            anyhow::bail!("Embedding 请求失败 ({}): {}", status, json);
        }

        let embedding: Vec<f32> = json["data"][0]["embedding"]
            .as_array()
            .ok_or_else(|| anyhow::anyhow!("Embedding 响应格式异常"))?
            .iter()
            .filter_map(|v| v.as_f64().map(|f| f as f32))
            .collect();

        Ok(embedding)
    }
}

/// 解析 SSE 流式响应块
fn parse_sse_chunk(text: &str) -> anyhow::Result<Vec<LlmStreamChunk>> {
    let mut chunks = Vec::new();
    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with(':') {
            continue;
        }
        if let Some(data) = line.strip_prefix("data: ") {
            if data == "[DONE]" {
                chunks.push(LlmStreamChunk {
                    content: String::new(),
                    finish_reason: Some("stop".to_string()),
                });
                continue;
            }
            if let Ok(json) = serde_json::from_str::<serde_json::Value>(data) {
                if let Some(delta) = json["choices"][0]["delta"].as_object() {
                    let content = delta
                        .get("content")
                        .and_then(|v| v.as_str())
                        .unwrap_or("")
                        .to_string();
                    let finish_reason = json["choices"][0]["finish_reason"]
                        .as_str()
                        .map(|s| s.to_string());
                    if !content.is_empty() || finish_reason.is_some() {
                        chunks.push(LlmStreamChunk {
                            content,
                            finish_reason,
                        });
                    }
                }
            }
        }
    }
    Ok(chunks)
}