use async_trait::async_trait;
use uuid::Uuid;

use crate::autopilot::entities::AutopilotSession;
use crate::citation::entities::CitationEntry;
use crate::knowledge::entities::{KnowledgeChunk, KnowledgeDocument, KnowledgeFolder};
use crate::project::entities::{ArgumentClaim, OutlineNode, Project, ProjectKnowledgeLink};

/// 论文项目仓储接口
#[async_trait]
pub trait ProjectRepository: Send + Sync {
    async fn create(&self, project: &Project) -> anyhow::Result<()>;
    async fn find_by_id(&self, id: &Uuid) -> anyhow::Result<Option<Project>>;
    async fn find_all(&self) -> anyhow::Result<Vec<Project>>;
    async fn update(&self, project: &Project) -> anyhow::Result<()>;
    async fn delete(&self, id: &Uuid) -> anyhow::Result<()>;

    // 大纲节点操作
    async fn create_outline_node(&self, node: &OutlineNode) -> anyhow::Result<()>;
    async fn find_outline_nodes(&self, project_id: &Uuid) -> anyhow::Result<Vec<OutlineNode>>;
    async fn update_outline_node(&self, node: &OutlineNode) -> anyhow::Result<()>;
    async fn delete_outline_node(&self, id: &Uuid) -> anyhow::Result<()>;

    // 论点操作
    async fn create_argument_claim(&self, claim: &ArgumentClaim) -> anyhow::Result<()>;
    async fn find_argument_claims(&self, project_id: &Uuid)
        -> anyhow::Result<Vec<ArgumentClaim>>;
    async fn update_argument_claim(&self, claim: &ArgumentClaim) -> anyhow::Result<()>;

    // 知识广场链接
    async fn create_project_link(&self, link: &ProjectKnowledgeLink) -> anyhow::Result<()>;
    async fn find_project_links(&self, project_id: &Uuid) -> anyhow::Result<Vec<ProjectKnowledgeLink>>;
    async fn delete_project_link(&self, id: &Uuid) -> anyhow::Result<()>;
}

/// 知识库仓储接口
#[async_trait]
pub trait KnowledgeRepository: Send + Sync {
    // 文档操作
    async fn create_document(&self, doc: &KnowledgeDocument) -> anyhow::Result<()>;
    async fn find_all_documents(&self) -> anyhow::Result<Vec<KnowledgeDocument>>;
    async fn find_document_by_id(
        &self,
        id: &Uuid,
    ) -> anyhow::Result<Option<KnowledgeDocument>>;
    async fn delete_document(&self, id: &Uuid) -> anyhow::Result<()>;
    async fn update_document(&self, doc: &KnowledgeDocument) -> anyhow::Result<()>;

    // 按文件夹过滤文档
    async fn find_documents_by_folder(
        &self,
        folder_id: &Uuid,
    ) -> anyhow::Result<Vec<KnowledgeDocument>>;

    async fn create_chunk(&self, chunk: &KnowledgeChunk) -> anyhow::Result<()>;
    async fn find_chunks_by_document(
        &self,
        document_id: &Uuid,
    ) -> anyhow::Result<Vec<KnowledgeChunk>>;
    async fn delete_chunks_by_document(&self, document_id: &Uuid) -> anyhow::Result<()>;

    // 文件夹操作
    async fn create_folder(&self, folder: &KnowledgeFolder) -> anyhow::Result<()>;
    async fn find_all_folders(&self) -> anyhow::Result<Vec<KnowledgeFolder>>;
    async fn find_folder_by_id(&self, id: &Uuid) -> anyhow::Result<Option<KnowledgeFolder>>;
    async fn update_folder(&self, folder: &KnowledgeFolder) -> anyhow::Result<()>;
    async fn delete_folder(&self, id: &Uuid) -> anyhow::Result<()>;
}

/// 引用仓储接口
#[async_trait]
pub trait CitationRepository: Send + Sync {
    async fn create_entry(&self, entry: &CitationEntry) -> anyhow::Result<()>;
    async fn find_by_project(&self, project_id: &Uuid)
        -> anyhow::Result<Vec<CitationEntry>>;
    async fn find_by_id(&self, id: &Uuid) -> anyhow::Result<Option<CitationEntry>>;
    async fn update_entry(&self, entry: &CitationEntry) -> anyhow::Result<()>;
    async fn delete_by_project(&self, project_id: &Uuid) -> anyhow::Result<()>;
}

/// 自动驾驶仓储接口
#[async_trait]
pub trait AutopilotRepository: Send + Sync {
    async fn create_session(&self, session: &AutopilotSession) -> anyhow::Result<()>;
    async fn find_session_by_project(
        &self,
        project_id: &Uuid,
    ) -> anyhow::Result<Option<AutopilotSession>>;
    async fn update_session(&self, session: &AutopilotSession) -> anyhow::Result<()>;
}

/// LLM 配置仓储接口
#[async_trait]
pub trait LlmConfigRepository: Send + Sync {
    async fn load_config_json(&self) -> anyhow::Result<Option<String>>;
    async fn save_config_json(&self, config_json: &str) -> anyhow::Result<()>;
}