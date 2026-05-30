use async_trait::async_trait;
use pengen_domain::traits::llm_service::{LlmRequest, LlmService, LlmStreamChunk};
use std::sync::{Arc, RwLock};
use tokio_stream::Stream;

pub struct DynamicLlmAdapter {
    inner: RwLock<Arc<dyn LlmService>>,
}

impl DynamicLlmAdapter {
    pub fn new(adapter: Arc<dyn LlmService>) -> Self {
        Self {
            inner: RwLock::new(adapter),
        }
    }

    pub fn swap(&self, new_adapter: Arc<dyn LlmService>) {
        if let Ok(mut guard) = self.inner.write() {
            *guard = new_adapter;
        }
    }
}

#[async_trait]
impl LlmService for DynamicLlmAdapter {
    async fn stream_generate(
        &self,
        request: LlmRequest,
    ) -> anyhow::Result<Box<dyn Stream<Item = anyhow::Result<LlmStreamChunk>> + Send + Unpin>>
    {
        let adapter = self.inner.read().unwrap().clone();
        adapter.stream_generate(request).await
    }

    async fn generate(&self, request: LlmRequest) -> anyhow::Result<String> {
        let adapter = self.inner.read().unwrap().clone();
        adapter.generate(request).await
    }

    async fn embed(&self, text: &str) -> anyhow::Result<Vec<f32>> {
        let adapter = self.inner.read().unwrap().clone();
        adapter.embed(text).await
    }
}