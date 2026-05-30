use async_trait::async_trait;
use pengen_domain::project::entities::{ArgumentClaim, OutlineNode, Project, ProjectKnowledgeLink};
use pengen_domain::project::value_objects::{OutlineNodeStatus, ProjectStatus};
use pengen_domain::traits::repository::ProjectRepository;
use sqlx::SqlitePool;
use uuid::Uuid;

pub struct SqliteProjectRepo {
    pool: SqlitePool,
}

impl SqliteProjectRepo {
    pub fn new(pool: SqlitePool) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl ProjectRepository for SqliteProjectRepo {
    async fn create(&self, project: &Project) -> anyhow::Result<()> {
        let status_str = match project.status {
            ProjectStatus::Drafting => "drafting",
            ProjectStatus::Reviewing => "reviewing",
            ProjectStatus::Completed => "completed",
        };
        let style_str = project.citation_style.as_str();
        let keywords = serde_json::to_string(&project.keywords)?;

        sqlx::query(
            "INSERT INTO projects (id, title, abstract_text, keywords, discipline,
             citation_style, target_word_count, current_word_count, status, created_at, updated_at)
             VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
        )
        .bind(project.id.to_string())
        .bind(&project.title)
        .bind(&project.abstract_text)
        .bind(&keywords)
        .bind(&project.discipline)
        .bind(style_str)
        .bind(project.target_word_count as i64)
        .bind(project.current_word_count as i64)
        .bind(status_str)
        .bind(project.created_at.to_rfc3339())
        .bind(project.updated_at.to_rfc3339())
        .execute(&self.pool)
        .await?;

        Ok(())
    }

    async fn find_by_id(&self, id: &Uuid) -> anyhow::Result<Option<Project>> {
        let row = sqlx::query_as::<_, ProjectRow>(
            "SELECT id, title, abstract_text, keywords, discipline,
             citation_style, target_word_count, current_word_count,
             status, created_at, updated_at FROM projects WHERE id = ?",
        )
        .bind(id.to_string())
        .fetch_optional(&self.pool)
        .await?;

        Ok(row.map(|r| r.into()))
    }

    async fn find_all(&self) -> anyhow::Result<Vec<Project>> {
        let rows = sqlx::query_as::<_, ProjectRow>(
            "SELECT id, title, abstract_text, keywords, discipline,
             citation_style, target_word_count, current_word_count,
             status, created_at, updated_at FROM projects ORDER BY updated_at DESC",
        )
        .fetch_all(&self.pool)
        .await?;

        Ok(rows.into_iter().map(|r| r.into()).collect())
    }

    async fn update(&self, project: &Project) -> anyhow::Result<()> {
        let status_str = match project.status {
            ProjectStatus::Drafting => "drafting",
            ProjectStatus::Reviewing => "reviewing",
            ProjectStatus::Completed => "completed",
        };
        let keywords = serde_json::to_string(&project.keywords)?;

        sqlx::query(
            "UPDATE projects SET title = ?, abstract_text = ?, keywords = ?,
             discipline = ?, citation_style = ?, target_word_count = ?,
             current_word_count = ?, status = ?, updated_at = ? WHERE id = ?",
        )
        .bind(&project.title)
        .bind(&project.abstract_text)
        .bind(&keywords)
        .bind(&project.discipline)
        .bind(project.citation_style.as_str())
        .bind(project.target_word_count as i64)
        .bind(project.current_word_count as i64)
        .bind(status_str)
        .bind(project.updated_at.to_rfc3339())
        .bind(project.id.to_string())
        .execute(&self.pool)
        .await?;

        Ok(())
    }

    async fn delete(&self, id: &Uuid) -> anyhow::Result<()> {
        sqlx::query("DELETE FROM projects WHERE id = ?")
            .bind(id.to_string())
            .execute(&self.pool)
            .await?;
        Ok(())
    }

    async fn create_outline_node(&self, node: &OutlineNode) -> anyhow::Result<()> {
        let status_str = match node.status {
            OutlineNodeStatus::Pending => "pending",
            OutlineNodeStatus::Writing => "writing",
            OutlineNodeStatus::Done => "done",
        };

        sqlx::query(
            "INSERT INTO outline_nodes (id, project_id, parent_id, title, level,
             argument_summary, estimated_citations, sort_order, status, content,
             created_at, updated_at)
             VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
        )
        .bind(node.id.to_string())
        .bind(node.project_id.to_string())
        .bind(node.parent_id.map(|id| id.to_string()))
        .bind(&node.title)
        .bind(node.level as i64)
        .bind(&node.argument_summary)
        .bind(node.estimated_citations as i64)
        .bind(node.sort_order)
        .bind(status_str)
        .bind(&node.content)
        .bind(node.created_at.to_rfc3339())
        .bind(node.updated_at.to_rfc3339())
        .execute(&self.pool)
        .await?;

        Ok(())
    }

    async fn find_outline_nodes(&self, project_id: &Uuid) -> anyhow::Result<Vec<OutlineNode>> {
        let rows = sqlx::query_as::<_, OutlineNodeRow>(
            "SELECT id, project_id, parent_id, title, level, argument_summary,
             estimated_citations, sort_order, status, content, created_at, updated_at
             FROM outline_nodes WHERE project_id = ? ORDER BY sort_order",
        )
        .bind(project_id.to_string())
        .fetch_all(&self.pool)
        .await?;

        Ok(rows.into_iter().map(|r| r.into()).collect())
    }

    async fn update_outline_node(&self, node: &OutlineNode) -> anyhow::Result<()> {
        let status_str = match node.status {
            OutlineNodeStatus::Pending => "pending",
            OutlineNodeStatus::Writing => "writing",
            OutlineNodeStatus::Done => "done",
        };

        sqlx::query(
            "UPDATE outline_nodes SET parent_id = ?, title = ?, level = ?,
             argument_summary = ?, estimated_citations = ?, sort_order = ?,
             status = ?, content = ?, updated_at = ? WHERE id = ?",
        )
        .bind(node.parent_id.map(|id| id.to_string()))
        .bind(&node.title)
        .bind(node.level as i64)
        .bind(&node.argument_summary)
        .bind(node.estimated_citations as i64)
        .bind(node.sort_order)
        .bind(status_str)
        .bind(&node.content)
        .bind(node.updated_at.to_rfc3339())
        .bind(node.id.to_string())
        .execute(&self.pool)
        .await?;

        Ok(())
    }

    async fn delete_outline_node(&self, id: &Uuid) -> anyhow::Result<()> {
        sqlx::query("DELETE FROM outline_nodes WHERE id = ?")
            .bind(id.to_string())
            .execute(&self.pool)
            .await?;
        Ok(())
    }

    async fn create_argument_claim(&self, claim: &ArgumentClaim) -> anyhow::Result<()> {
        sqlx::query(
            "INSERT INTO argument_claims (id, project_id, section_id, claim, evidence,
             source_ref, verified, created_at) VALUES (?, ?, ?, ?, ?, ?, ?, ?)",
        )
        .bind(claim.id.to_string())
        .bind(claim.project_id.to_string())
        .bind(claim.section_id.to_string())
        .bind(&claim.claim)
        .bind(&claim.evidence)
        .bind(claim.source_ref.map(|id| id.to_string()))
        .bind(claim.verified as i64)
        .bind(claim.created_at.to_rfc3339())
        .execute(&self.pool)
        .await?;

        Ok(())
    }

    async fn find_argument_claims(
        &self,
        project_id: &Uuid,
    ) -> anyhow::Result<Vec<ArgumentClaim>> {
        let rows = sqlx::query_as::<_, ArgumentClaimRow>(
            "SELECT id, project_id, section_id, claim, evidence, source_ref, verified,
             created_at FROM argument_claims WHERE project_id = ?",
        )
        .bind(project_id.to_string())
        .fetch_all(&self.pool)
        .await?;

        Ok(rows.into_iter().map(|r| r.into()).collect())
    }

    async fn update_argument_claim(&self, claim: &ArgumentClaim) -> anyhow::Result<()> {
        sqlx::query(
            "UPDATE argument_claims SET claim = ?, evidence = ?, source_ref = ?,
             verified = ? WHERE id = ?",
        )
        .bind(&claim.claim)
        .bind(&claim.evidence)
        .bind(claim.source_ref.map(|id| id.to_string()))
        .bind(claim.verified as i64)
        .bind(claim.id.to_string())
        .execute(&self.pool)
        .await?;

        Ok(())
    }

    // ── 知识广场链接 ──

    async fn create_project_link(
        &self,
        link: &ProjectKnowledgeLink,
    ) -> anyhow::Result<()> {
        let link_type_str = match link.link_type {
            pengen_domain::project::entities::KnowledgeLinkType::Knowledge => "knowledge",
            pengen_domain::project::entities::KnowledgeLinkType::Style => "style",
            pengen_domain::project::entities::KnowledgeLinkType::Prompt => "prompt",
        };

        sqlx::query(
            "INSERT OR IGNORE INTO project_knowledge_links (id, project_id, resource_id, resource_name, link_type, created_at)
             VALUES (?, ?, ?, ?, ?, ?)",
        )
        .bind(link.id.to_string())
        .bind(link.project_id.to_string())
        .bind(link.resource_id.to_string())
        .bind(&link.resource_name)
        .bind(link_type_str)
        .bind(link.created_at.to_rfc3339())
        .execute(&self.pool)
        .await?;

        Ok(())
    }

    async fn find_project_links(
        &self,
        project_id: &Uuid,
    ) -> anyhow::Result<Vec<ProjectKnowledgeLink>> {
        let rows = sqlx::query_as::<_, LinkRow>(
            "SELECT id, project_id, resource_id, resource_name, link_type, created_at
             FROM project_knowledge_links WHERE project_id = ? ORDER BY created_at",
        )
        .bind(project_id.to_string())
        .fetch_all(&self.pool)
        .await?;

        Ok(rows.into_iter().map(|r| r.into()).collect())
    }

    async fn delete_project_link(&self, id: &Uuid) -> anyhow::Result<()> {
        sqlx::query("DELETE FROM project_knowledge_links WHERE id = ?")
            .bind(id.to_string())
            .execute(&self.pool)
            .await?;
        Ok(())
    }
}

#[derive(sqlx::FromRow)]
struct LinkRow {
    id: String,
    project_id: String,
    resource_id: String,
    resource_name: String,
    link_type: String,
    created_at: String,
}

impl From<LinkRow> for ProjectKnowledgeLink {
    fn from(r: LinkRow) -> Self {
        use pengen_domain::project::entities::KnowledgeLinkType;
        Self {
            id: Uuid::parse_str(&r.id).unwrap_or_default(),
            project_id: Uuid::parse_str(&r.project_id).unwrap_or_default(),
            resource_id: Uuid::parse_str(&r.resource_id).unwrap_or_default(),
            resource_name: r.resource_name,
            link_type: match r.link_type.as_str() {
                "style" => KnowledgeLinkType::Style,
                "prompt" => KnowledgeLinkType::Prompt,
                _ => KnowledgeLinkType::Knowledge,
            },
            created_at: chrono::DateTime::parse_from_rfc3339(&r.created_at)
                .unwrap_or_default()
                .with_timezone(&chrono::Utc),
        }
    }
}

// ── SQLx 行映射结构体 ──

#[derive(sqlx::FromRow)]
struct ProjectRow {
    id: String,
    title: String,
    abstract_text: Option<String>,
    keywords: String,
    discipline: Option<String>,
    citation_style: String,
    target_word_count: i64,
    current_word_count: i64,
    status: String,
    created_at: String,
    updated_at: String,
}

impl From<ProjectRow> for Project {
    fn from(r: ProjectRow) -> Self {
        use pengen_domain::project::value_objects::CitationStyle;
        Self {
            id: Uuid::parse_str(&r.id).unwrap_or_default(),
            title: r.title,
            abstract_text: r.abstract_text,
            keywords: serde_json::from_str(&r.keywords).unwrap_or_default(),
            discipline: r.discipline,
            citation_style: CitationStyle::from_str(&r.citation_style)
                .unwrap_or(CitationStyle::Gb7714),
            target_word_count: r.target_word_count as u32,
            current_word_count: r.current_word_count as u32,
            status: match r.status.as_str() {
                "reviewing" => ProjectStatus::Reviewing,
                "completed" => ProjectStatus::Completed,
                _ => ProjectStatus::Drafting,
            },
            created_at: chrono::DateTime::parse_from_rfc3339(&r.created_at)
                .unwrap_or_default()
                .with_timezone(&chrono::Utc),
            updated_at: chrono::DateTime::parse_from_rfc3339(&r.updated_at)
                .unwrap_or_default()
                .with_timezone(&chrono::Utc),
        }
    }
}

#[derive(sqlx::FromRow)]
struct OutlineNodeRow {
    id: String,
    project_id: String,
    parent_id: Option<String>,
    title: String,
    level: i64,
    argument_summary: Option<String>,
    estimated_citations: i64,
    sort_order: i32,
    status: String,
    content: Option<String>,
    created_at: String,
    updated_at: String,
}

impl From<OutlineNodeRow> for OutlineNode {
    fn from(r: OutlineNodeRow) -> Self {
        Self {
            id: Uuid::parse_str(&r.id).unwrap_or_default(),
            project_id: Uuid::parse_str(&r.project_id).unwrap_or_default(),
            parent_id: r.parent_id.as_deref().and_then(|s| Uuid::parse_str(s).ok()),
            title: r.title,
            level: r.level as u8,
            argument_summary: r.argument_summary,
            estimated_citations: r.estimated_citations as u32,
            sort_order: r.sort_order,
            status: match r.status.as_str() {
                "writing" => OutlineNodeStatus::Writing,
                "done" => OutlineNodeStatus::Done,
                _ => OutlineNodeStatus::Pending,
            },
            content: r.content,
            created_at: chrono::DateTime::parse_from_rfc3339(&r.created_at)
                .unwrap_or_default()
                .with_timezone(&chrono::Utc),
            updated_at: chrono::DateTime::parse_from_rfc3339(&r.updated_at)
                .unwrap_or_default()
                .with_timezone(&chrono::Utc),
        }
    }
}

#[derive(sqlx::FromRow)]
struct ArgumentClaimRow {
    id: String,
    project_id: String,
    section_id: String,
    claim: String,
    evidence: Option<String>,
    source_ref: Option<String>,
    verified: i64,
    created_at: String,
}

impl From<ArgumentClaimRow> for ArgumentClaim {
    fn from(r: ArgumentClaimRow) -> Self {
        Self {
            id: Uuid::parse_str(&r.id).unwrap_or_default(),
            project_id: Uuid::parse_str(&r.project_id).unwrap_or_default(),
            section_id: Uuid::parse_str(&r.section_id).unwrap_or_default(),
            claim: r.claim,
            evidence: r.evidence,
            source_ref: r.source_ref.as_deref().and_then(|s| Uuid::parse_str(s).ok()),
            verified: r.verified != 0,
            created_at: chrono::DateTime::parse_from_rfc3339(&r.created_at)
                .unwrap_or_default()
                .with_timezone(&chrono::Utc),
        }
    }
}