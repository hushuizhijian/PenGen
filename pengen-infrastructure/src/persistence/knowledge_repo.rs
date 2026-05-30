use async_trait::async_trait;
use pengen_domain::knowledge::entities::{KnowledgeChunk, KnowledgeDocument, KnowledgeFolder};
use pengen_domain::knowledge::value_objects::FileType;
use pengen_domain::traits::repository::KnowledgeRepository;
use sqlx::SqlitePool;
use uuid::Uuid;

pub struct SqliteKnowledgeRepo {
    pool: SqlitePool,
}

impl SqliteKnowledgeRepo {
    pub fn new(pool: SqlitePool) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl KnowledgeRepository for SqliteKnowledgeRepo {
    async fn create_document(&self, doc: &KnowledgeDocument) -> anyhow::Result<()> {
        let metadata_json = serde_json::to_string(&doc.metadata)?;
        let file_type_str = match doc.file_type {
            FileType::Pdf => "pdf",
            FileType::Docx => "docx",
            FileType::Html => "html",
            FileType::Txt => "txt",
        };

        sqlx::query(
            "INSERT INTO knowledge_documents (id, file_name, file_path, file_type,
             chunk_count, indexed_at, metadata_json, folder_id, created_at)
             VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?)",
        )
        .bind(doc.id.to_string())
        .bind(&doc.file_name)
        .bind(&doc.file_path)
        .bind(file_type_str)
        .bind(doc.chunk_count as i64)
        .bind(doc.indexed_at.map(|t| t.to_rfc3339()))
        .bind(&metadata_json)
        .bind(doc.folder_id.map(|id| id.to_string()))
        .bind(doc.created_at.to_rfc3339())
        .execute(&self.pool)
        .await?;

        Ok(())
    }

    async fn find_all_documents(&self) -> anyhow::Result<Vec<KnowledgeDocument>> {
        let rows = sqlx::query_as::<_, DocRow>(
            "SELECT id, file_name, file_path, file_type, chunk_count, indexed_at,
             metadata_json, folder_id, created_at FROM knowledge_documents ORDER BY created_at DESC",
        )
        .fetch_all(&self.pool)
        .await?;

        Ok(rows.into_iter().map(|r| r.into()).collect())
    }

    async fn find_document_by_id(&self, id: &Uuid) -> anyhow::Result<Option<KnowledgeDocument>> {
        let row = sqlx::query_as::<_, DocRow>(
            "SELECT id, file_name, file_path, file_type, chunk_count, indexed_at,
             metadata_json, folder_id, created_at FROM knowledge_documents WHERE id = ?",
        )
        .bind(id.to_string())
        .fetch_optional(&self.pool)
        .await?;

        Ok(row.map(|r| r.into()))
    }

    async fn find_documents_by_folder(
        &self,
        folder_id: &Uuid,
    ) -> anyhow::Result<Vec<KnowledgeDocument>> {
        let rows = sqlx::query_as::<_, DocRow>(
            "SELECT id, file_name, file_path, file_type, chunk_count, indexed_at,
             metadata_json, folder_id, created_at FROM knowledge_documents
             WHERE folder_id = ? ORDER BY created_at DESC",
        )
        .bind(folder_id.to_string())
        .fetch_all(&self.pool)
        .await?;

        Ok(rows.into_iter().map(|r| r.into()).collect())
    }

    async fn delete_document(&self, id: &Uuid) -> anyhow::Result<()> {
        sqlx::query("DELETE FROM knowledge_documents WHERE id = ?")
            .bind(id.to_string())
            .execute(&self.pool)
            .await?;
        Ok(())
    }

    async fn update_document(&self, doc: &KnowledgeDocument) -> anyhow::Result<()> {
        let metadata_json = serde_json::to_string(&doc.metadata)?;

        sqlx::query(
            "UPDATE knowledge_documents SET file_name = ?, file_type = ?,
             chunk_count = ?, indexed_at = ?, metadata_json = ?, folder_id = ? WHERE id = ?",
        )
        .bind(&doc.file_name)
        .bind(match doc.file_type {
            FileType::Pdf => "pdf",
            FileType::Docx => "docx",
            FileType::Html => "html",
            FileType::Txt => "txt",
        })
        .bind(doc.chunk_count as i64)
        .bind(doc.indexed_at.map(|t| t.to_rfc3339()))
        .bind(&metadata_json)
        .bind(doc.folder_id.map(|id| id.to_string()))
        .bind(doc.id.to_string())
        .execute(&self.pool)
        .await?;

        Ok(())
    }

    async fn create_chunk(&self, chunk: &KnowledgeChunk) -> anyhow::Result<()> {
        sqlx::query(
            "INSERT INTO knowledge_chunks (id, document_id, chunk_index, content,
             token_count, page_ref, lance_id, created_at)
             VALUES (?, ?, ?, ?, ?, ?, ?, ?)",
        )
        .bind(chunk.id.to_string())
        .bind(chunk.document_id.to_string())
        .bind(chunk.chunk_index as i64)
        .bind(&chunk.content)
        .bind(chunk.token_count as i64)
        .bind(&chunk.page_ref)
        .bind(&chunk.lance_id)
        .bind(chunk.created_at.to_rfc3339())
        .execute(&self.pool)
        .await?;

        Ok(())
    }

    async fn find_chunks_by_document(
        &self,
        document_id: &Uuid,
    ) -> anyhow::Result<Vec<KnowledgeChunk>> {
        let rows = sqlx::query_as::<_, ChunkRow>(
            "SELECT id, document_id, chunk_index, content, token_count, page_ref,
             lance_id, created_at FROM knowledge_chunks WHERE document_id = ?
             ORDER BY chunk_index",
        )
        .bind(document_id.to_string())
        .fetch_all(&self.pool)
        .await?;

        Ok(rows.into_iter().map(|r| r.into()).collect())
    }

    async fn delete_chunks_by_document(&self, document_id: &Uuid) -> anyhow::Result<()> {
        sqlx::query("DELETE FROM knowledge_chunks WHERE document_id = ?")
            .bind(document_id.to_string())
            .execute(&self.pool)
            .await?;
        Ok(())
    }

    // ── 文件夹 CRUD ──

    async fn create_folder(&self, folder: &KnowledgeFolder) -> anyhow::Result<()> {
        sqlx::query(
            "INSERT INTO knowledge_folders (id, name, parent_id, sort_order, created_at, updated_at)
             VALUES (?, ?, ?, ?, ?, ?)",
        )
        .bind(folder.id.to_string())
        .bind(&folder.name)
        .bind(folder.parent_id.map(|id| id.to_string()))
        .bind(folder.sort_order)
        .bind(folder.created_at.to_rfc3339())
        .bind(folder.updated_at.to_rfc3339())
        .execute(&self.pool)
        .await?;
        Ok(())
    }

    async fn find_all_folders(&self) -> anyhow::Result<Vec<KnowledgeFolder>> {
        let rows = sqlx::query_as::<_, FolderRow>(
            "SELECT id, name, parent_id, sort_order, created_at, updated_at
             FROM knowledge_folders ORDER BY sort_order, created_at",
        )
        .fetch_all(&self.pool)
        .await?;

        Ok(rows.into_iter().map(|r| r.into()).collect())
    }

    async fn find_folder_by_id(&self, id: &Uuid) -> anyhow::Result<Option<KnowledgeFolder>> {
        let row = sqlx::query_as::<_, FolderRow>(
            "SELECT id, name, parent_id, sort_order, created_at, updated_at
             FROM knowledge_folders WHERE id = ?",
        )
        .bind(id.to_string())
        .fetch_optional(&self.pool)
        .await?;

        Ok(row.map(|r| r.into()))
    }

    async fn update_folder(&self, folder: &KnowledgeFolder) -> anyhow::Result<()> {
        sqlx::query(
            "UPDATE knowledge_folders SET name = ?, parent_id = ?, sort_order = ?,
             updated_at = ? WHERE id = ?",
        )
        .bind(&folder.name)
        .bind(folder.parent_id.map(|id| id.to_string()))
        .bind(folder.sort_order)
        .bind(folder.updated_at.to_rfc3339())
        .bind(folder.id.to_string())
        .execute(&self.pool)
        .await?;
        Ok(())
    }

    async fn delete_folder(&self, id: &Uuid) -> anyhow::Result<()> {
        sqlx::query("UPDATE knowledge_documents SET folder_id = NULL WHERE folder_id = ?")
            .bind(id.to_string())
            .execute(&self.pool)
            .await?;

        sqlx::query("DELETE FROM knowledge_folders WHERE id = ?")
            .bind(id.to_string())
            .execute(&self.pool)
            .await?;
        Ok(())
    }
}

#[derive(sqlx::FromRow)]
struct DocRow {
    id: String,
    file_name: String,
    file_path: String,
    file_type: String,
    chunk_count: i64,
    indexed_at: Option<String>,
    metadata_json: String,
    folder_id: Option<String>,
    created_at: String,
}

impl From<DocRow> for KnowledgeDocument {
    fn from(r: DocRow) -> Self {
        Self {
            id: Uuid::parse_str(&r.id).unwrap_or_default(),
            file_name: r.file_name,
            file_path: r.file_path,
            file_type: FileType::from_extension(&r.file_type).unwrap_or(FileType::Txt),
            chunk_count: r.chunk_count as u32,
            indexed_at: r.indexed_at.and_then(|s| {
                chrono::DateTime::parse_from_rfc3339(&s)
                    .ok()
                    .map(|dt| dt.with_timezone(&chrono::Utc))
            }),
            metadata: serde_json::from_str(&r.metadata_json).unwrap_or_default(),
            folder_id: r.folder_id.and_then(|s| Uuid::parse_str(&s).ok()),
            created_at: chrono::DateTime::parse_from_rfc3339(&r.created_at)
                .unwrap_or_default()
                .with_timezone(&chrono::Utc),
        }
    }
}

#[derive(sqlx::FromRow)]
struct FolderRow {
    id: String,
    name: String,
    parent_id: Option<String>,
    sort_order: i64,
    created_at: String,
    updated_at: String,
}

impl From<FolderRow> for KnowledgeFolder {
    fn from(r: FolderRow) -> Self {
        Self {
            id: Uuid::parse_str(&r.id).unwrap_or_default(),
            name: r.name,
            parent_id: r.parent_id.and_then(|s| Uuid::parse_str(&s).ok()),
            sort_order: r.sort_order as i32,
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
struct ChunkRow {
    id: String,
    document_id: String,
    chunk_index: i64,
    content: String,
    token_count: i64,
    page_ref: Option<String>,
    lance_id: Option<String>,
    created_at: String,
}

impl From<ChunkRow> for KnowledgeChunk {
    fn from(r: ChunkRow) -> Self {
        Self {
            id: Uuid::parse_str(&r.id).unwrap_or_default(),
            document_id: Uuid::parse_str(&r.document_id).unwrap_or_default(),
            chunk_index: r.chunk_index as u32,
            content: r.content,
            token_count: r.token_count as u32,
            page_ref: r.page_ref,
            lance_id: r.lance_id,
            created_at: chrono::DateTime::parse_from_rfc3339(&r.created_at)
                .unwrap_or_default()
                .with_timezone(&chrono::Utc),
        }
    }
}