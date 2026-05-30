use pengen_domain::project::entities::{Project, ProjectKnowledgeLink, KnowledgeLinkType};
use pengen_domain::project::value_objects::CitationStyle;
use pengen_domain::traits::repository::ProjectRepository;
use std::sync::Arc;
use uuid::Uuid;

/// 项目管理服务
pub struct ProjectService {
    repo: Arc<dyn ProjectRepository>,
}

impl ProjectService {
    pub fn new(repo: Arc<dyn ProjectRepository>) -> Self {
        Self { repo }
    }

    /// 创建新项目
    pub async fn create_project(
        &self,
        title: String,
        citation_style: CitationStyle,
        target_word_count: u32,
        discipline: Option<String>,
    ) -> anyhow::Result<Project> {
        let project = Project::new(title, citation_style, target_word_count, discipline);
        self.repo.create(&project).await?;
        tracing::info!("项目创建成功: {}", project.id);
        Ok(project)
    }

    /// 获取项目列表
    pub async fn list_projects(&self) -> anyhow::Result<Vec<Project>> {
        self.repo.find_all().await
    }

    /// 获取项目详情
    pub async fn get_project(&self, id: &Uuid) -> anyhow::Result<Option<Project>> {
        self.repo.find_by_id(id).await
    }

    /// 更新项目
    pub async fn update_project(&self, project: &Project) -> anyhow::Result<()> {
        self.repo.update(project).await
    }

    /// 删除项目
    pub async fn delete_project(&self, id: &Uuid) -> anyhow::Result<()> {
        self.repo.delete(id).await
    }

    // ── 知识广场链接 ──

    /// 创建项目知识链接
    pub async fn create_knowledge_link(
        &self,
        project_id: &Uuid,
        resource_id: &Uuid,
        resource_name: &str,
        link_type: KnowledgeLinkType,
    ) -> anyhow::Result<ProjectKnowledgeLink> {
        let link = ProjectKnowledgeLink {
            id: Uuid::new_v4(),
            project_id: *project_id,
            resource_id: *resource_id,
            resource_name: resource_name.to_string(),
            link_type,
            created_at: chrono::Utc::now(),
        };
        self.repo.create_project_link(&link).await?;
        Ok(link)
    }

    /// 查询项目知识链接
    pub async fn list_knowledge_links(
        &self,
        project_id: &Uuid,
    ) -> anyhow::Result<Vec<ProjectKnowledgeLink>> {
        self.repo.find_project_links(project_id).await
    }

    /// 删除项目知识链接
    pub async fn delete_knowledge_link(&self, id: &Uuid) -> anyhow::Result<()> {
        self.repo.delete_project_link(id).await
    }
}