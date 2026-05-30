use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::project::value_objects::CitationStyle;

/// 引用注册表条目
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CitationEntry {
    pub id: Uuid,
    pub project_id: Uuid,
    pub document_id: Option<Uuid>,
    pub chunk_id: Option<Uuid>,
    /// 按选定格式格式化后的引用文本
    pub formatted_text: String,
    pub authors: Vec<String>,
    pub year: Option<i32>,
    pub title: Option<String>,
    pub journal: Option<String>,
    pub doi: Option<String>,
    pub url: Option<String>,
    /// 在正文中被引用的次数
    pub usage_count: u32,
    pub created_at: DateTime<Utc>,
}

impl CitationEntry {
    /// 根据格式重新生成 formatted_text（由 formatter 服务调用）
    pub fn format_for_style(&self, _style: &CitationStyle) -> String {
        self.formatted_text.clone()
    }
}