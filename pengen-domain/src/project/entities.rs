use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::value_objects::{CitationStyle, OutlineNodeStatus, ProjectStatus};

/// 论文项目聚合根
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Project {
    pub id: Uuid,
    pub title: String,
    pub abstract_text: Option<String>,
    pub keywords: Vec<String>,
    pub discipline: Option<String>,
    pub citation_style: CitationStyle,
    pub target_word_count: u32,
    pub current_word_count: u32,
    pub status: ProjectStatus,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl Project {
    pub fn new(
        title: String,
        citation_style: CitationStyle,
        target_word_count: u32,
        discipline: Option<String>,
    ) -> Self {
        let now = Utc::now();
        Self {
            id: Uuid::new_v4(),
            title,
            abstract_text: None,
            keywords: vec![],
            discipline,
            citation_style,
            target_word_count,
            current_word_count: 0,
            status: ProjectStatus::Drafting,
            created_at: now,
            updated_at: now,
        }
    }
}

/// 大纲树节点
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OutlineNode {
    pub id: Uuid,
    pub project_id: Uuid,
    pub parent_id: Option<Uuid>,
    pub title: String,
    /// 标题层级：1=一级标题，2=二级，以此类推
    pub level: u8,
    /// 本节点核心论点摘要
    pub argument_summary: Option<String>,
    /// 预计引用数量
    pub estimated_citations: u32,
    /// 在大纲中的排序
    pub sort_order: i32,
    /// 节点状态
    pub status: OutlineNodeStatus,
    /// 生成的正文内容（Markdown）
    pub content: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl OutlineNode {
    pub fn new(
        project_id: Uuid,
        parent_id: Option<Uuid>,
        title: String,
        level: u8,
        sort_order: i32,
    ) -> Self {
        let now = Utc::now();
        Self {
            id: Uuid::new_v4(),
            project_id,
            parent_id,
            title,
            level,
            argument_summary: None,
            estimated_citations: 0,
            sort_order,
            status: OutlineNodeStatus::Pending,
            content: None,
            created_at: now,
            updated_at: now,
        }
    }
}

/// 论点声明 — 论点图谱三元组中的节点
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ArgumentClaim {
    pub id: Uuid,
    pub project_id: Uuid,
    pub section_id: Uuid,
    /// 主张
    pub claim: String,
    /// 论据
    pub evidence: Option<String>,
    /// 知识库来源引用ID（关联 citation_registry）
    pub source_ref: Option<Uuid>,
    /// 自动校验是否通过
    pub verified: bool,
    pub created_at: DateTime<Utc>,
}

impl ArgumentClaim {
    pub fn new(
        project_id: Uuid,
        section_id: Uuid,
        claim: String,
    ) -> Self {
        Self {
            id: Uuid::new_v4(),
            project_id,
            section_id,
            claim,
            evidence: None,
            source_ref: None,
            verified: false,
            created_at: Utc::now(),
        }
    }
}

/// 项目-知识链接（知识广场）
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProjectKnowledgeLink {
    pub id: Uuid,
    pub project_id: Uuid,
    pub resource_id: Uuid,
    pub resource_name: String,
    pub link_type: KnowledgeLinkType,
    pub created_at: DateTime<Utc>,
}

/// 知识链接类型
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum KnowledgeLinkType {
    #[serde(rename = "knowledge")]
    Knowledge,
    #[serde(rename = "style")]
    Style,
    #[serde(rename = "prompt")]
    Prompt,
}