use async_trait::async_trait;
use pengen_domain::traits::repository::LlmConfigRepository;
use sqlx::SqlitePool;

pub struct SqliteLlmConfigRepo {
    pool: SqlitePool,
}

impl SqliteLlmConfigRepo {
    pub fn new(pool: SqlitePool) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl LlmConfigRepository for SqliteLlmConfigRepo {
    async fn load_config_json(&self) -> anyhow::Result<Option<String>> {
        let row: Option<(String,)> = sqlx::query_as(
            "SELECT config_json FROM llm_config WHERE id = 'default'",
        )
        .fetch_optional(&self.pool)
        .await?;

        Ok(row.map(|r| r.0))
    }

    async fn save_config_json(&self, config_json: &str) -> anyhow::Result<()> {
        let now = chrono::Utc::now().to_rfc3339();
        sqlx::query(
            "INSERT INTO llm_config (id, config_json, updated_at) VALUES ('default', ?1, ?2)
             ON CONFLICT(id) DO UPDATE SET config_json = ?1, updated_at = ?2",
        )
        .bind(config_json)
        .bind(&now)
        .execute(&self.pool)
        .await?;
        Ok(())
    }
}