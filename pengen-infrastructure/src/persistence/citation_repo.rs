use async_trait::async_trait;
use pengen_domain::citation::entities::CitationEntry;
use pengen_domain::traits::repository::CitationRepository;
use sqlx::SqlitePool;
use uuid::Uuid;

pub struct SqliteCitationRepo {
    pool: SqlitePool,
}

impl SqliteCitationRepo {
    pub fn new(pool: SqlitePool) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl CitationRepository for SqliteCitationRepo {
    async fn create_entry(&self, entry: &CitationEntry) -> anyhow::Result<()> {
        let authors_json = serde_json::to_string(&entry.authors)?;

        sqlx::query(
            "INSERT INTO citation_registry (id, project_id, document_id, chunk_id,
             formatted_text, authors, year, title, journal, doi, url, usage_count,
             created_at) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
        )
        .bind(entry.id.to_string())
        .bind(entry.project_id.to_string())
        .bind(entry.document_id.map(|id| id.to_string()))
        .bind(entry.chunk_id.map(|id| id.to_string()))
        .bind(&entry.formatted_text)
        .bind(&authors_json)
        .bind(entry.year)
        .bind(&entry.title)
        .bind(&entry.journal)
        .bind(&entry.doi)
        .bind(&entry.url)
        .bind(entry.usage_count as i64)
        .bind(entry.created_at.to_rfc3339())
        .execute(&self.pool)
        .await?;

        Ok(())
    }

    async fn find_by_project(&self, project_id: &Uuid) -> anyhow::Result<Vec<CitationEntry>> {
        let rows = sqlx::query_as::<_, CitationRow>(
            "SELECT id, project_id, document_id, chunk_id, formatted_text, authors,
             year, title, journal, doi, url, usage_count, created_at
             FROM citation_registry WHERE project_id = ? ORDER BY created_at",
        )
        .bind(project_id.to_string())
        .fetch_all(&self.pool)
        .await?;

        Ok(rows.into_iter().map(|r| r.into()).collect())
    }

    async fn find_by_id(&self, id: &Uuid) -> anyhow::Result<Option<CitationEntry>> {
        let row = sqlx::query_as::<_, CitationRow>(
            "SELECT id, project_id, document_id, chunk_id, formatted_text, authors,
             year, title, journal, doi, url, usage_count, created_at
             FROM citation_registry WHERE id = ?",
        )
        .bind(id.to_string())
        .fetch_optional(&self.pool)
        .await?;

        Ok(row.map(|r| r.into()))
    }

    async fn update_entry(&self, entry: &CitationEntry) -> anyhow::Result<()> {
        let authors_json = serde_json::to_string(&entry.authors)?;

        sqlx::query(
            "UPDATE citation_registry SET formatted_text = ?, authors = ?, year = ?,
             title = ?, journal = ?, doi = ?, url = ?, usage_count = ? WHERE id = ?",
        )
        .bind(&entry.formatted_text)
        .bind(&authors_json)
        .bind(entry.year)
        .bind(&entry.title)
        .bind(&entry.journal)
        .bind(&entry.doi)
        .bind(&entry.url)
        .bind(entry.usage_count as i64)
        .bind(entry.id.to_string())
        .execute(&self.pool)
        .await?;

        Ok(())
    }

    async fn delete_by_project(&self, project_id: &Uuid) -> anyhow::Result<()> {
        sqlx::query("DELETE FROM citation_registry WHERE project_id = ?")
            .bind(project_id.to_string())
            .execute(&self.pool)
            .await?;
        Ok(())
    }
}

#[derive(sqlx::FromRow)]
struct CitationRow {
    id: String,
    project_id: String,
    document_id: Option<String>,
    chunk_id: Option<String>,
    formatted_text: String,
    authors: String,
    year: Option<i32>,
    title: Option<String>,
    journal: Option<String>,
    doi: Option<String>,
    url: Option<String>,
    usage_count: i64,
    created_at: String,
}

impl From<CitationRow> for CitationEntry {
    fn from(r: CitationRow) -> Self {
        Self {
            id: Uuid::parse_str(&r.id).unwrap_or_default(),
            project_id: Uuid::parse_str(&r.project_id).unwrap_or_default(),
            document_id: r.document_id.as_deref().and_then(|s| Uuid::parse_str(s).ok()),
            chunk_id: r.chunk_id.as_deref().and_then(|s| Uuid::parse_str(s).ok()),
            formatted_text: r.formatted_text,
            authors: serde_json::from_str(&r.authors).unwrap_or_default(),
            year: r.year,
            title: r.title,
            journal: r.journal,
            doi: r.doi,
            url: r.url,
            usage_count: r.usage_count as u32,
            created_at: chrono::DateTime::parse_from_rfc3339(&r.created_at)
                .unwrap_or_default()
                .with_timezone(&chrono::Utc),
        }
    }
}