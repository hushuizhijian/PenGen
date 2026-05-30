use pengen_domain::citation::entities::CitationEntry;
use pengen_domain::project::value_objects::CitationStyle;
use pengen_domain::traits::repository::CitationRepository;
use std::sync::Arc;
use uuid::Uuid;

/// 引用管理服务
pub struct CitationService {
    repo: Arc<dyn CitationRepository>,
}

impl CitationService {
    pub fn new(repo: Arc<dyn CitationRepository>) -> Self {
        Self { repo }
    }

    /// 添加引用
    pub async fn add_citation(&self, entry: &CitationEntry) -> anyhow::Result<()> {
        self.repo.create_entry(entry).await
    }

    /// 获取项目所有引用
    pub async fn list_citations(
        &self,
        project_id: &Uuid,
    ) -> anyhow::Result<Vec<CitationEntry>> {
        self.repo.find_by_project(project_id).await
    }

    /// 按格式重新生成所有引用文本
    pub async fn reformat_all(
        &self,
        project_id: &Uuid,
        style: &CitationStyle,
    ) -> anyhow::Result<()> {
        let mut entries = self.repo.find_by_project(project_id).await?;
        for entry in &mut entries {
            entry.formatted_text = format_entry(entry, style);
            self.repo.update_entry(entry).await?;
        }
        Ok(())
    }

    /// 清除项目所有引用
    pub async fn clear_project(&self, project_id: &Uuid) -> anyhow::Result<()> {
        self.repo.delete_by_project(project_id).await
    }
}

/// 按格式生成引用文本（简化版）
fn format_entry(entry: &CitationEntry, style: &CitationStyle) -> String {
    match style {
        CitationStyle::Gb7714 => format_gb7714(entry),
        CitationStyle::Apa => format_apa(entry),
        CitationStyle::Mla => format_mla(entry),
    }
}

fn format_gb7714(entry: &CitationEntry) -> String {
    let authors = entry.authors.join("; ");
    let year = entry.year.map(|y| y.to_string()).unwrap_or_default();
    let title = entry.title.as_deref().unwrap_or("");
    let journal = entry.journal.as_deref().unwrap_or("");

    format!("{}. {}[J]. {}, {}.", authors, title, journal, year)
}

fn format_apa(entry: &CitationEntry) -> String {
    let authors = entry.authors.join(", ");
    let year = entry
        .year
        .map(|y| format!("({})", y))
        .unwrap_or_default();
    let title = entry.title.as_deref().unwrap_or("");
    let journal = entry.journal.as_deref().unwrap_or("");

    format!("{} {}. {}. {}.", authors, year, title, journal)
}

fn format_mla(entry: &CitationEntry) -> String {
    let authors = entry.authors.join(", ");
    let title = entry.title.as_deref().unwrap_or("");
    let journal = entry.journal.as_deref().unwrap_or("");
    let year = entry.year.map(|y| y.to_string()).unwrap_or_default();

    format!("{}. \"{}.\" {} ({})", authors, title, journal, year)
}