use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// 自动驾驶会话
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AutopilotSession {
    pub id: Uuid,
    pub project_id: Uuid,
    pub status: SessionStatus,
    pub current_phase: AutopilotPhase,
    pub current_section_id: Option<Uuid>,
    pub token_used: u64,
    pub error_count: u32,
    /// JSON 格式的断点快照数据
    pub checkpoint_data: Option<String>,
    pub started_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

/// 会话状态
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum SessionStatus {
    Running,
    Paused,
    Completed,
    Failed,
}

/// 自动驾驶阶段
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum AutopilotPhase {
    /// 初始状态，尚未开始
    Idle,
    /// 阶段一：大纲生成
    Outlining,
    /// 阶段二：逐节生成
    Writing,
    /// 阶段三：完成
    Finalizing,
}

/// 检查点快照（用于断点恢复）
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Checkpoint {
    pub session_id: Uuid,
    pub phase: AutopilotPhase,
    pub completed_sections: Vec<Uuid>,
    pub last_section_id: Option<Uuid>,
    pub updated_at: DateTime<Utc>,
}