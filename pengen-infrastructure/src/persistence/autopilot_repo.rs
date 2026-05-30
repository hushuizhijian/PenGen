use async_trait::async_trait;
use pengen_domain::autopilot::entities::{
    AutopilotPhase, AutopilotSession, SessionStatus,
};
use pengen_domain::traits::repository::AutopilotRepository;
use sqlx::SqlitePool;
use uuid::Uuid;

pub struct SqliteAutopilotRepo {
    pool: SqlitePool,
}

impl SqliteAutopilotRepo {
    pub fn new(pool: SqlitePool) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl AutopilotRepository for SqliteAutopilotRepo {
    async fn create_session(&self, session: &AutopilotSession) -> anyhow::Result<()> {
        let status_str = session_status_str(&session.status);
        let phase_str = autopilot_phase_str(&session.current_phase);

        sqlx::query(
            "INSERT INTO autopilot_sessions (id, project_id, status, current_phase,
             current_section_id, token_used, error_count, checkpoint_data,
             started_at, updated_at)
             VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
        )
        .bind(session.id.to_string())
        .bind(session.project_id.to_string())
        .bind(status_str)
        .bind(phase_str)
        .bind(session.current_section_id.map(|id| id.to_string()))
        .bind(session.token_used as i64)
        .bind(session.error_count as i64)
        .bind(&session.checkpoint_data)
        .bind(session.started_at.to_rfc3339())
        .bind(session.updated_at.to_rfc3339())
        .execute(&self.pool)
        .await?;

        Ok(())
    }

    async fn find_session_by_project(
        &self,
        project_id: &Uuid,
    ) -> anyhow::Result<Option<AutopilotSession>> {
        let row = sqlx::query_as::<_, SessionRow>(
            "SELECT id, project_id, status, current_phase, current_section_id,
             token_used, error_count, checkpoint_data, started_at, updated_at
             FROM autopilot_sessions WHERE project_id = ?",
        )
        .bind(project_id.to_string())
        .fetch_optional(&self.pool)
        .await?;

        Ok(row.map(|r| r.into()))
    }

    async fn update_session(&self, session: &AutopilotSession) -> anyhow::Result<()> {
        let status_str = session_status_str(&session.status);
        let phase_str = autopilot_phase_str(&session.current_phase);

        sqlx::query(
            "UPDATE autopilot_sessions SET status = ?, current_phase = ?,
             current_section_id = ?, token_used = ?, error_count = ?,
             checkpoint_data = ?, updated_at = ? WHERE id = ?",
        )
        .bind(status_str)
        .bind(phase_str)
        .bind(session.current_section_id.map(|id| id.to_string()))
        .bind(session.token_used as i64)
        .bind(session.error_count as i64)
        .bind(&session.checkpoint_data)
        .bind(session.updated_at.to_rfc3339())
        .bind(session.id.to_string())
        .execute(&self.pool)
        .await?;

        Ok(())
    }
}

fn session_status_str(status: &SessionStatus) -> &'static str {
    match status {
        SessionStatus::Running => "running",
        SessionStatus::Paused => "paused",
        SessionStatus::Completed => "completed",
        SessionStatus::Failed => "failed",
    }
}

fn autopilot_phase_str(phase: &AutopilotPhase) -> &'static str {
    match phase {
        AutopilotPhase::Idle => "idle",
        AutopilotPhase::Outlining => "outlining",
        AutopilotPhase::Writing => "writing",
        AutopilotPhase::Finalizing => "finalizing",
    }
}

#[derive(sqlx::FromRow)]
struct SessionRow {
    id: String,
    project_id: String,
    status: String,
    current_phase: String,
    current_section_id: Option<String>,
    token_used: i64,
    error_count: i64,
    checkpoint_data: Option<String>,
    started_at: String,
    updated_at: String,
}

impl From<SessionRow> for AutopilotSession {
    fn from(r: SessionRow) -> Self {
        Self {
            id: Uuid::parse_str(&r.id).unwrap_or_default(),
            project_id: Uuid::parse_str(&r.project_id).unwrap_or_default(),
            status: match r.status.as_str() {
                "paused" => SessionStatus::Paused,
                "completed" => SessionStatus::Completed,
                "failed" => SessionStatus::Failed,
                _ => SessionStatus::Running,
            },
            current_phase: match r.current_phase.as_str() {
                "outlining" => AutopilotPhase::Outlining,
                "writing" => AutopilotPhase::Writing,
                "finalizing" => AutopilotPhase::Finalizing,
                _ => AutopilotPhase::Idle,
            },
            current_section_id: r
                .current_section_id
                .as_deref()
                .and_then(|s| Uuid::parse_str(s).ok()),
            token_used: r.token_used as u64,
            error_count: r.error_count as u32,
            checkpoint_data: r.checkpoint_data,
            started_at: chrono::DateTime::parse_from_rfc3339(&r.started_at)
                .unwrap_or_default()
                .with_timezone(&chrono::Utc),
            updated_at: chrono::DateTime::parse_from_rfc3339(&r.updated_at)
                .unwrap_or_default()
                .with_timezone(&chrono::Utc),
        }
    }
}