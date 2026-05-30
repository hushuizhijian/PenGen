use sqlx::sqlite::{SqliteConnectOptions, SqlitePool, SqlitePoolOptions};
use std::collections::HashSet;
use std::path::Path;

/// 创建 SQLite 连接池
pub async fn create_pool(database_url: &str) -> anyhow::Result<SqlitePool> {
    // 相对路径时确保父目录存在
    if !database_url.starts_with("sqlite://") && !database_url.starts_with("sqlite:") {
        let path = Path::new(database_url);
        if let Some(parent) = path.parent() {
            if !parent.as_os_str().is_empty() {
                tokio::fs::create_dir_all(parent).await.ok();
            }
        }
    }

    let options: SqliteConnectOptions = database_url.parse()?;

    let pool = SqlitePoolOptions::new()
        .max_connections(5)
        .connect_with(options)
        .await?;

    // 启用 WAL 模式和外键约束
    sqlx::query("PRAGMA journal_mode=WAL;")
        .execute(&pool)
        .await?;
    sqlx::query("PRAGMA foreign_keys=ON;")
        .execute(&pool)
        .await?;

    Ok(pool)
}

/// 运行数据库迁移（带版本追踪，每个迁移只执行一次）
pub async fn run_migrations(pool: &SqlitePool) -> anyhow::Result<()> {
    // 创建迁移追踪表
    sqlx::query(
        "CREATE TABLE IF NOT EXISTS _migrations (
            name TEXT PRIMARY KEY,
            applied_at TEXT NOT NULL
        )",
    )
    .execute(pool)
    .await?;

    // 读取已应用的迁移名
    let applied_rows: Vec<String> = sqlx::query_scalar("SELECT name FROM _migrations")
        .fetch_all(pool)
        .await
        .unwrap_or_default();
    let applied: HashSet<String> = applied_rows.into_iter().collect();

    let migrations: &[(&str, &str)] = &[
        ("001_init", include_str!("migrations/001_init.sql")),
        ("002_folders", include_str!("migrations/002_folders.sql")),
        ("003_style_prompt", include_str!("migrations/003_style_prompt.sql")),
    ];

    let mut new_count = 0;

    for (name, migration_sql) in migrations {
        if applied.contains(*name) {
            tracing::debug!("迁移 {} 已应用，跳过", name);
            continue;
        }

        // 003 特殊检查：如果 project_knowledge_links 已是新格式（resource_id 列），跳过迁移
        if *name == "003_style_prompt" {
            let is_new_format: bool = sqlx::query_scalar::<_, i64>(
                "SELECT COUNT(*) FROM pragma_table_info('project_knowledge_links') WHERE name='resource_id'",
            )
            .fetch_one(pool)
            .await
            .map(|c| c > 0)
            .unwrap_or(false);

            if is_new_format {
                tracing::info!("迁移 {} 检测到已为新格式，标记为已应用", name);
                let now = chrono::Utc::now().to_rfc3339();
                sqlx::query("INSERT OR IGNORE INTO _migrations (name, applied_at) VALUES (?, ?)")
                    .bind(name)
                    .bind(&now)
                    .execute(pool)
                    .await?;
                new_count += 1;
                continue;
            }
        }

        tracing::info!("执行迁移: {}", name);
        for statement in migration_sql.split(';') {
            let trimmed = statement.trim();
            if trimmed.is_empty() {
                continue;
            }
            // 迁移语句使用 .ok() 容忍幂等操作（如 ALTER TABLE ADD COLUMN 列已存在）
            sqlx::query(trimmed).execute(pool).await.ok();
        }

        // 记录迁移已应用
        let now = chrono::Utc::now().to_rfc3339();
        sqlx::query("INSERT INTO _migrations (name, applied_at) VALUES (?, ?)")
            .bind(name)
            .bind(&now)
            .execute(pool)
            .await?;

        new_count += 1;
    }

    tracing::info!(
        "数据库迁移完成（{} 个已应用，{} 个新执行，共 {} 个文件）",
        applied.len(),
        new_count,
        migrations.len()
    );
    Ok(())
}