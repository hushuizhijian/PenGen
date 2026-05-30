use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::value_objects::{DocumentMetadata, FileType};

/// 知识库文件夹
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct KnowledgeFolder {
    pub id: Uuid,
    pub name: String,
    pub parent_id: Option<Uuid>,
    pub sort_order: i32,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

/// 知识文档注册记录
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct KnowledgeDocument {
    pub id: Uuid,
    pub file_name: String,
    pub file_path: String,
    pub file_type: FileType,
    pub chunk_count: u32,
    pub indexed_at: Option<DateTime<Utc>>,
    pub metadata: DocumentMetadata,
    pub folder_id: Option<Uuid>,
    pub created_at: DateTime<Utc>,
}

/// 知识文档分块
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct KnowledgeChunk {
    pub id: Uuid,
    pub document_id: Uuid,
    /// 分块在文档中的序号
    pub chunk_index: u32,
    /// 分块文本内容
    pub content: String,
    /// token 估算数
    pub token_count: u32,
    /// 页码或段落号溯源引用
    pub page_ref: Option<String>,
    /// LanceDB 中的向量记录 ID
    pub lance_id: Option<String>,
    pub created_at: DateTime<Utc>,
}