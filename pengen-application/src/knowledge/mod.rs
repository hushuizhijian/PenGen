use pengen_domain::knowledge::entities::{KnowledgeChunk, KnowledgeDocument, KnowledgeFolder};
use pengen_domain::knowledge::value_objects::{DocumentMetadata, FileType};
use pengen_domain::traits::llm_service::LlmService;
use pengen_domain::traits::repository::KnowledgeRepository;
use std::sync::Arc;
use uuid::Uuid;

/// 知识库管理服务
pub struct KnowledgeService {
    repo: Arc<dyn KnowledgeRepository>,
    llm: Arc<dyn LlmService>,
}

impl KnowledgeService {
    pub fn new(
        repo: Arc<dyn KnowledgeRepository>,
        llm: Arc<dyn LlmService>,
    ) -> Self {
        Self { repo, llm }
    }

    /// 添加知识文档（先注册，再分块，再向量化）
    pub async fn add_document(
        &self,
        file_name: String,
        file_path: String,
        file_type: FileType,
        content: String,
        metadata: DocumentMetadata,
        folder_id: Option<Uuid>,
    ) -> anyhow::Result<KnowledgeDocument> {
        let mut doc = KnowledgeDocument {
            id: Uuid::new_v4(),
            file_name,
            file_path,
            file_type,
            chunk_count: 0,
            indexed_at: None,
            metadata,
            folder_id,
            created_at: chrono::Utc::now(),
        };

        self.repo.create_document(&doc).await?;

        // 分块文本（按段落 + 滑动窗口 512 字符）
        let chunks = split_into_chunks(&content, 512);
        doc.chunk_count = chunks.len() as u32;

        for (i, chunk_text) in chunks.iter().enumerate() {
            let chunk = KnowledgeChunk {
                id: Uuid::new_v4(),
                document_id: doc.id,
                chunk_index: i as u32,
                content: chunk_text.clone(),
                token_count: estimate_tokens(chunk_text),
                page_ref: None,
                lance_id: None,
                created_at: chrono::Utc::now(),
            };
            self.repo.create_chunk(&chunk).await?;
        }

        doc.indexed_at = Some(chrono::Utc::now());
        self.repo.update_document(&doc).await?;

        tracing::info!("知识文档添加完成: {} ({} 个分块)", doc.id, doc.chunk_count);
        Ok(doc)
    }

    /// 文档列表
    pub async fn list_documents(&self) -> anyhow::Result<Vec<KnowledgeDocument>> {
        self.repo.find_all_documents().await
    }

    /// 删除文档及其所有分块
    pub async fn delete_document(&self, id: &Uuid) -> anyhow::Result<()> {
        self.repo.delete_chunks_by_document(id).await?;
        self.repo.delete_document(id).await?;
        tracing::info!("知识文档已删除: {}", id);
        Ok(())
    }

    /// RAG 检索：根据查询文本返回相关文档片段
    pub async fn retrieve(
        &self,
        _query: &str,
        _top_k: usize,
    ) -> anyhow::Result<Vec<KnowledgeChunk>> {
        // 向量检索流程:
        // 1. llm.embed(query) -> 查询向量
        // 2. vector_db.search(query_embedding, top_k) -> 向量检索结果
        // 3. 根据 chunk_id 从 repo 加载完整内容
        // 4. 返回 Top-K 分块
        tracing::info!("RAG 检索: query_len={}", _query.len());
        Ok(vec![])
    }

    // ── 文件夹 CRUD ──

    /// 创建知识库文件夹
    pub async fn create_folder(&self, name: &str, parent_id: Option<Uuid>) -> anyhow::Result<KnowledgeFolder> {
        let folder = KnowledgeFolder {
            id: Uuid::new_v4(),
            name: name.to_string(),
            parent_id,
            sort_order: 0,
            created_at: chrono::Utc::now(),
            updated_at: chrono::Utc::now(),
        };
        self.repo.create_folder(&folder).await?;
        tracing::info!("文件夹创建成功: {} (parent={:?})", folder.name, folder.parent_id);
        Ok(folder)
    }

    /// 列出所有文件夹
    pub async fn list_folders(&self) -> anyhow::Result<Vec<KnowledgeFolder>> {
        self.repo.find_all_folders().await
    }

    /// 重命名文件夹
    pub async fn rename_folder(&self, id: &Uuid, new_name: &str) -> anyhow::Result<()> {
        let mut folder = self.repo
            .find_folder_by_id(id)
            .await?
            .ok_or_else(|| anyhow::anyhow!("文件夹不存在: {}", id))?;
        folder.name = new_name.to_string();
        folder.updated_at = chrono::Utc::now();
        self.repo.update_folder(&folder).await?;
        Ok(())
    }

    /// 删除文件夹（内部文档自动解除关联）
    pub async fn delete_folder(&self, id: &Uuid) -> anyhow::Result<()> {
        self.repo.delete_folder(id).await?;
        tracing::info!("文件夹已删除: {}", id);
        Ok(())
    }

    /// 按文件夹查询文档
    pub async fn list_documents_by_folder(
        &self,
        folder_id: &Uuid,
    ) -> anyhow::Result<Vec<KnowledgeDocument>> {
        self.repo.find_documents_by_folder(folder_id).await
    }

    /// 移动文档到文件夹
    pub async fn move_document_to_folder(
        &self,
        doc_id: &Uuid,
        folder_id: Option<Uuid>,
    ) -> anyhow::Result<()> {
        let mut doc = self.repo
            .find_document_by_id(doc_id)
            .await?
            .ok_or_else(|| anyhow::anyhow!("文档不存在: {}", doc_id))?;
        doc.folder_id = folder_id;
        self.repo.update_document(&doc).await?;
        Ok(())
    }
}

/// 简单分块：按字符数滑动窗口切割（UTF-8 安全版本）
fn split_into_chunks(text: &str, chunk_size: usize) -> Vec<String> {
    let mut chunks = Vec::new();
    let mut byte_start = 0;
    while byte_start < text.len() {
        let byte_end = (byte_start + chunk_size).min(text.len());
        // 确保 byte_end 落在有效的 UTF-8 字符边界上，避免中文字符被截断导致 panic
        let safe_end = if byte_end < text.len() {
            text.ceil_char_boundary(byte_end)
        } else {
            byte_end
        };
        // 向后扩展至完整段落结束
        let mut actual_end = safe_end;
        if safe_end < text.len() {
            if let Some(pos) = text[safe_end..].find("\n\n") {
                actual_end = safe_end + pos;
            }
        }
        actual_end = actual_end.min(text.len());
        let chunk = text[byte_start..actual_end].trim().to_string();
        if !chunk.is_empty() {
            chunks.push(chunk);
        }
        byte_start = actual_end;
    }
    chunks
}

/// 简单 token 估算：中文按字符数，英文按空格分词
fn estimate_tokens(text: &str) -> u32 {
    let chars = text.chars().count();
    // 粗略估算: 中文 ~1 char/token, 英文 ~4 char/token
    let is_mainly_chinese = text.chars().filter(|c| c > &'\u{4e00}').count() as f64
        / chars.max(1) as f64
        > 0.3;
    if is_mainly_chinese {
        (chars as f64 * 0.75) as u32
    } else {
        (chars as f64 / 3.5) as u32
    }
}