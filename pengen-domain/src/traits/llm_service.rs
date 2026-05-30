use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use tokio_stream::Stream;

/// LLM 消息
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChatMessage {
    pub role: String,
    pub content: String,
}

impl ChatMessage {
    pub fn system(content: impl Into<String>) -> Self {
        Self {
            role: "system".to_string(),
            content: content.into(),
        }
    }

    pub fn user(content: impl Into<String>) -> Self {
        Self {
            role: "user".to_string(),
            content: content.into(),
        }
    }

    pub fn assistant(content: impl Into<String>) -> Self {
        Self {
            role: "assistant".to_string(),
            content: content.into(),
        }
    }
}

/// LLM 生成请求
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LlmRequest {
    pub messages: Vec<ChatMessage>,
    pub temperature: Option<f32>,
    pub max_tokens: Option<u32>,
    pub stream: bool,
}

/// LLM 生成响应片段（流式）
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LlmStreamChunk {
    pub content: String,
    pub finish_reason: Option<String>,
}

/// LLM 服务统一接口（OpenAI 兼容协议）
#[async_trait]
pub trait LlmService: Send + Sync {
    /// 流式生成
    async fn stream_generate(
        &self,
        request: LlmRequest,
    ) -> anyhow::Result<Box<dyn Stream<Item = anyhow::Result<LlmStreamChunk>> + Send + Unpin>>;

    /// 非流式生成（用于大纲、审阅等一次性调用）
    async fn generate(&self, request: LlmRequest) -> anyhow::Result<String>;

    /// 生成文本的嵌入向量
    async fn embed(&self, text: &str) -> anyhow::Result<Vec<f32>>;
}