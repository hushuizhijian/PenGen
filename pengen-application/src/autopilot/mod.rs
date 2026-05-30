use pengen_domain::autopilot::entities::{
    AutopilotPhase, AutopilotSession, Checkpoint, SessionStatus,
};
use pengen_domain::project::entities::OutlineNode;
use pengen_domain::project::value_objects::OutlineNodeStatus;
use pengen_domain::traits::repository::{AutopilotRepository, ProjectRepository};
use std::sync::Arc;
use tokio::sync::broadcast;
use uuid::Uuid;

use crate::outline::OutlineService;
use crate::quality::{QualityReport, QualityService};
use crate::writing::WritingService;
use tokio_stream::StreamExt;

/// 熔断阈值：连续错误超过此数自动暂停
const MAX_ERROR_THRESHOLD: u32 = 5;

/// SSE 推送事件 — 后台任务 → 前端
#[derive(Clone, Debug, serde::Serialize)]
pub struct AutopilotEvent {
    #[serde(rename = "type")]
    pub event_type: String,
    pub message: String,
    pub data: serde_json::Value,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub timestamp: Option<String>,
    /// 本次操作消耗 Token
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tokens_consumed: Option<u64>,
    /// 累计消耗 Token
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total_tokens: Option<u64>,
    /// 审阅评分 (0-100)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub review_score: Option<f32>,
    /// 当前错误计数
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error_count: Option<u32>,
    /// 阶段进度百分比
    #[serde(skip_serializing_if = "Option::is_none")]
    pub progress_percent: Option<f32>,
}

impl AutopilotEvent {
    pub fn phase_change(phase: &str, message: &str) -> Self {
        Self {
            event_type: "phase_change".into(),
            message: message.into(),
            data: serde_json::json!({"phase": phase}),
            timestamp: Some(chrono::Utc::now().to_rfc3339()),
            tokens_consumed: None,
            total_tokens: None,
            review_score: None,
            error_count: None,
            progress_percent: None,
        }
    }

    pub fn section_written(node_id: &str, title: &str, word_count: usize) -> Self {
        Self {
            event_type: "section_complete".into(),
            message: format!("章节完成: {}", title),
            data: serde_json::json!({
                "section_id": node_id,
                "section_title": title,
                "word_count": word_count
            }),
            timestamp: Some(chrono::Utc::now().to_rfc3339()),
            tokens_consumed: None,
            total_tokens: None,
            review_score: None,
            error_count: None,
            progress_percent: None,
        }
    }

    pub fn section_progress(
        node_id: &str,
        title: &str,
        current: u64,
        target: u64,
        progress_pct: f32,
        total_tokens: u64,
    ) -> Self {
        Self {
            event_type: "section_progress".into(),
            message: format!("正在生成: {}", title),
            data: serde_json::json!({
                "section_id": node_id,
                "section_title": title,
                "current_words": current,
                "target_words": target
            }),
            timestamp: Some(chrono::Utc::now().to_rfc3339()),
            tokens_consumed: None,
            total_tokens: Some(total_tokens),
            review_score: None,
            error_count: None,
            progress_percent: Some(progress_pct),
        }
    }

    pub fn token_usage(section_title: &str, consumed: u64, total: u64) -> Self {
        Self {
            event_type: "token_usage".into(),
            message: format!("Token 消耗: {} (本) / {} (累)", consumed, total),
            data: serde_json::json!({
                "section_title": section_title,
                "tokens_consumed": consumed,
                "total_tokens": total
            }),
            timestamp: Some(chrono::Utc::now().to_rfc3339()),
            tokens_consumed: Some(consumed),
            total_tokens: Some(total),
            review_score: None,
            error_count: None,
            progress_percent: None,
        }
    }

    pub fn review_result(
        section_title: &str,
        score: f32,
        passed: bool,
        issues: &[String],
    ) -> Self {
        Self {
            event_type: "review_result".into(),
            message: format!("审阅: {} ({} 分)", section_title, score),
            data: serde_json::json!({
                "section_title": section_title,
                "score": score,
                "passed": passed,
                "issues": issues
            }),
            timestamp: Some(chrono::Utc::now().to_rfc3339()),
            tokens_consumed: None,
            total_tokens: None,
            review_score: Some(score),
            error_count: None,
            progress_percent: None,
        }
    }

    pub fn circuit_breaker(error_count: u32, threshold: u32, is_open: bool) -> Self {
        Self {
            event_type: "circuit_breaker".into(),
            message: if is_open {
                format!("熔断器已打开: {}/{} 连续错误", error_count, threshold)
            } else {
                format!("错误计数: {}/{}", error_count, threshold)
            },
            data: serde_json::json!({
                "error_count": error_count,
                "threshold": threshold,
                "is_open": is_open
            }),
            timestamp: Some(chrono::Utc::now().to_rfc3339()),
            tokens_consumed: None,
            total_tokens: None,
            review_score: None,
            error_count: Some(error_count),
            progress_percent: None,
        }
    }

    pub fn error(message: &str) -> Self {
        Self {
            event_type: "error".into(),
            message: message.into(),
            data: serde_json::json!({}),
            timestamp: Some(chrono::Utc::now().to_rfc3339()),
            tokens_consumed: None,
            total_tokens: None,
            review_score: None,
            error_count: None,
            progress_percent: None,
        }
    }
}

/// 自动驾驶守护进程 — 全自动写作状态机
pub struct AutopilotService {
    project_repo: Arc<dyn ProjectRepository>,
    session_repo: Arc<dyn AutopilotRepository>,
    outline_service: Arc<OutlineService>,
    writing_service: Arc<WritingService>,
    quality_service: Arc<QualityService>,
}

impl AutopilotService {
    pub fn new(
        project_repo: Arc<dyn ProjectRepository>,
        session_repo: Arc<dyn AutopilotRepository>,
        outline_service: Arc<OutlineService>,
        writing_service: Arc<WritingService>,
        quality_service: Arc<QualityService>,
    ) -> Self {
        Self {
            project_repo,
            session_repo,
            outline_service,
            writing_service,
            quality_service,
        }
    }

    /// 启动自动驾驶会话
    pub async fn start_session(
        &self,
        project_id: Uuid,
    ) -> anyhow::Result<AutopilotSession> {
        let session = AutopilotSession {
            id: Uuid::new_v4(),
            project_id,
            status: SessionStatus::Running,
            current_phase: AutopilotPhase::Idle,
            current_section_id: None,
            token_used: 0,
            error_count: 0,
            checkpoint_data: None,
            started_at: chrono::Utc::now(),
            updated_at: chrono::Utc::now(),
        };

        self.session_repo.create_session(&session).await?;
        tracing::info!("自动驾驶会话已创建: {}", session.id);

        Ok(session)
    }

    /// 查询项目的自动驾驶会话
    pub async fn find_session(
        &self,
        project_id: &Uuid,
    ) -> anyhow::Result<Option<AutopilotSession>> {
        self.session_repo.find_session_by_project(project_id).await
    }

    /// 阶段一：生成大纲
    pub async fn run_outlining(
        &self,
        session: &mut AutopilotSession,
        title: &str,
        discipline: Option<&str>,
    ) -> anyhow::Result<Vec<OutlineNode>> {
        session.current_phase = AutopilotPhase::Outlining;
        self.session_repo.update_session(session).await?;

        let project = self
            .project_repo
            .find_by_id(&session.project_id)
            .await?
            .ok_or_else(|| anyhow::anyhow!("项目不存在"))?;

        let nodes = self
            .outline_service
            .generate_outline(
                &session.project_id,
                title,
                discipline,
                &project.citation_style,
            )
            .await?;

        tracing::info!("大纲生成完成: {} 个节点", nodes.len());
        Ok(nodes)
    }

    /// 阶段二：逐节生成（无事件版本，保留兼容）
    pub async fn run_writing(
        &self,
        session: &mut AutopilotSession,
    ) -> anyhow::Result<Vec<QualityReport>> {
        session.current_phase = AutopilotPhase::Writing;
        self.session_repo.update_session(session).await?;

        let nodes = self
            .project_repo
            .find_outline_nodes(&session.project_id)
            .await?;

        let project = self
            .project_repo
            .find_by_id(&session.project_id)
            .await?
            .ok_or_else(|| anyhow::anyhow!("项目不存在"))?;

        let mut reports = Vec::new();

        for node in &nodes {
            if node.status == OutlineNodeStatus::Done {
                continue;
            }

            session.current_section_id = Some(node.id);
            self.session_repo.update_session(session).await?;

            tracing::info!("开始生成章节: {}", node.title);

            let mut stream = self
                .writing_service
                .generate_section_stream(node, &project, &[])
                .await?;

            let mut content = String::new();
            while let Some(chunk) = stream.next().await {
                match chunk {
                    Ok(c) => {
                        content.push_str(&c.content);
                        session.token_used += c.content.len() as u64;
                    }
                    Err(e) => {
                        session.error_count += 1;
                        tracing::error!("章节生成出错: {}", e);
                    }
                }
            }

            self.writing_service
                .save_section_content(&session.project_id, &node.id, content.clone())
                .await?;

            let report = self
                .quality_service
                .review_section(&project, &node.title, &content)
                .await?;

            if !report.passed {
                tracing::warn!("章节 {} 审阅未通过: {:?}", node.title, report);
            }

            reports.push(report);

            save_checkpoint(session, &reports);
            self.session_repo.update_session(session).await?;
        }

        Ok(reports)
    }

    /// 阶段三：完成
    pub async fn finalize(&self, session: &mut AutopilotSession) -> anyhow::Result<()> {
        session.current_phase = AutopilotPhase::Finalizing;
        session.status = SessionStatus::Completed;
        self.session_repo.update_session(session).await?;

        tracing::info!("自动驾驶会话完成: {}", session.id);
        Ok(())
    }

    /// 暂停自动驾驶
    pub async fn pause_session(
        &self,
        project_id: &Uuid,
    ) -> anyhow::Result<AutopilotSession> {
        let mut session = self
            .session_repo
            .find_session_by_project(project_id)
            .await?
            .ok_or_else(|| anyhow::anyhow!("未找到该项目的自动驾驶会话，请先启动"))?;

        session.status = SessionStatus::Paused;
        session.updated_at = chrono::Utc::now();
        self.session_repo.update_session(&session).await?;

        tracing::info!("自动驾驶会话已暂停: {}", session.id);
        Ok(session)
    }

    /// 恢复自动驾驶
    pub async fn resume_session(
        &self,
        project_id: &Uuid,
    ) -> anyhow::Result<AutopilotSession> {
        let mut session = self
            .session_repo
            .find_session_by_project(project_id)
            .await?
            .ok_or_else(|| anyhow::anyhow!("未找到该项目的自动驾驶会话，请先启动"))?;

        session.status = SessionStatus::Running;
        session.updated_at = chrono::Utc::now();
        self.session_repo.update_session(&session).await?;

        tracing::info!("自动驾驶会话已恢复: {}", session.id);
        Ok(session)
    }

    /// 查询熔断器状态
    pub async fn get_circuit_breaker(
        &self,
        project_id: &Uuid,
    ) -> anyhow::Result<CircuitBreakerStatus> {
        let session = self.find_session(project_id).await?;
        match session {
            Some(s) => {
                let is_open = s.error_count >= MAX_ERROR_THRESHOLD;
                Ok(CircuitBreakerStatus {
                    error_count: s.error_count,
                    threshold: MAX_ERROR_THRESHOLD,
                    is_open,
                    is_running: s.status == SessionStatus::Running,
                })
            }
            None => Ok(CircuitBreakerStatus {
                error_count: 0,
                threshold: MAX_ERROR_THRESHOLD,
                is_open: false,
                is_running: false,
            }),
        }
    }

    /// 自动驾驶主循环 — 作为后台任务在 tokio::spawn 中运行
    /// 智能阶段判断：已有大纲 → 跳过生成，直接写作
    pub async fn run_autopilot_loop(
        self: Arc<Self>,
        project_id: Uuid,
        title: String,
        discipline: Option<String>,
        event_tx: broadcast::Sender<AutopilotEvent>,
    ) {
        let session_result = self.find_session(&project_id).await;
        let mut session = match session_result {
            Ok(Some(s)) => s,
            Ok(None) => {
                let _ = event_tx.send(AutopilotEvent::error("未找到自动驾驶会话"));
                return;
            }
            Err(e) => {
                let _ = event_tx.send(AutopilotEvent::error(&format!("查询会话失败: {}", e)));
                return;
            }
        };

        let existing_nodes = self
            .project_repo
            .find_outline_nodes(&project_id)
            .await
            .unwrap_or_default();

        let nodes = if existing_nodes.is_empty() {
            let _ = event_tx.send(AutopilotEvent::phase_change(
                "outlining",
                "大纲为空，开始自动生成...",
            ));

            match self
                .run_outlining(&mut session, &title, discipline.as_deref())
                .await
            {
                Ok(n) => {
                    let _ = event_tx.send(AutopilotEvent::token_usage(
                        "大纲生成",
                        n.len() as u64 * 200,
                        session.token_used,
                    ));
                    n
                }
                Err(e) => {
                    let _ = event_tx.send(AutopilotEvent::error(&format!(
                        "大纲生成失败: {}",
                        e
                    )));
                    self.set_session_error(&mut session).await;
                    return;
                }
            }
        } else {
            let _ = event_tx.send(AutopilotEvent::phase_change(
                "writing",
                &format!(
                    "已有 {} 个大纲节点，跳过生成，直接进入逐节写作",
                    existing_nodes.len()
                ),
            ));
            existing_nodes
        };

        let total_nodes = nodes.len();
        let pending_count = nodes
            .iter()
            .filter(|n| n.status != OutlineNodeStatus::Done)
            .count();
        let _ = event_tx.send(AutopilotEvent::phase_change(
            "writing",
            &format!(
                "大纲就绪（{} 节，{} 节待写），开始逐节写作",
                total_nodes, pending_count
            ),
        ));

        if pending_count == 0 {
            let _ = event_tx.send(AutopilotEvent::phase_change(
                "completed",
                "所有章节已完成，无需写作",
            ));
            let _ = self.finalize(&mut session).await;
            return;
        }

        let reports = match self.run_writing_with_events(&mut session, &event_tx).await {
            Ok(r) => r,
            Err(e) => {
                let _ = event_tx.send(AutopilotEvent::error(&format!(
                    "写作阶段出错: {}",
                    e
                )));
                self.set_session_error(&mut session).await;
                return;
            }
        };

        let _ = event_tx.send(AutopilotEvent::phase_change(
            "finalizing",
            &format!("写作完成，共生成 {} 份审阅报告", reports.len()),
        ));

        let _ = self.finalize(&mut session).await;

        let _ = event_tx.send(AutopilotEvent::token_usage(
            "全部完成",
            0,
            session.token_used,
        ));
        let _ = event_tx.send(AutopilotEvent::phase_change(
            "completed",
            &format!(
                "自动驾驶全部完成！累计 Token: {}",
                session.token_used
            ),
        ));

        tracing::info!("自动驾驶循环结束: {}", session.id);
    }

    /// 带事件广播 + 熔断保护的逐节写作循环
    async fn run_writing_with_events(
        &self,
        session: &mut AutopilotSession,
        event_tx: &broadcast::Sender<AutopilotEvent>,
    ) -> anyhow::Result<Vec<QualityReport>> {
        session.current_phase = AutopilotPhase::Writing;
        self.session_repo.update_session(session).await?;

        let nodes = self
            .project_repo
            .find_outline_nodes(&session.project_id)
            .await?;

        let project = self
            .project_repo
            .find_by_id(&session.project_id)
            .await?
            .ok_or_else(|| anyhow::anyhow!("项目不存在"))?;

        let total_nodes = nodes.len();
        let mut reports = Vec::new();
        let mut completed_count = 0u32;

        for node in &nodes {
            if node.status == OutlineNodeStatus::Done {
                tracing::info!("跳过已完成章节: {}", node.title);
                completed_count += 1;
                continue;
            }

            session.current_section_id = Some(node.id);
            self.session_repo.update_session(session).await?;

            tracing::info!("开始生成章节: {}", node.title);
            let target_words = project.target_word_count.max(500) as u64;
            let _ = event_tx.send(AutopilotEvent::section_progress(
                &node.id.to_string(),
                &node.title,
                0,
                target_words,
                0.0,
                session.token_used,
            ));

            let tokens_before = session.token_used;
            let mut stream = self
                .writing_service
                .generate_section_stream(node, &project, &[])
                .await?;

            let mut content = String::new();
            while let Some(chunk) = stream.next().await {
                match chunk {
                    Ok(c) => {
                        content.push_str(&c.content);
                        session.token_used += c.content.len() as u64;
                    }
                    Err(e) => {
                        session.error_count += 1;
                        tracing::error!("章节生成出错: {}", e);
                        let _ = event_tx.send(AutopilotEvent::circuit_breaker(
                            session.error_count,
                            MAX_ERROR_THRESHOLD,
                            session.error_count >= MAX_ERROR_THRESHOLD,
                        ));
                        if session.error_count >= MAX_ERROR_THRESHOLD {
                            let _ = event_tx.send(AutopilotEvent::error(
                                "连续错误超过阈值，熔断器触发，自动驾驶自动暂停",
                            ));
                            self.set_session_error(session).await;
                            return Err(anyhow::anyhow!(
                                "熔断触发: {}/{} 连续错误",
                                session.error_count,
                                MAX_ERROR_THRESHOLD
                            ));
                        }
                    }
                }
            }

            let tokens_this_section = session.token_used - tokens_before;
            let _ = event_tx.send(AutopilotEvent::token_usage(
                &node.title,
                tokens_this_section,
                session.token_used,
            ));

            self.writing_service
                .save_section_content(&session.project_id, &node.id, content.clone())
                .await?;

            let word_count = content.chars().count();
            let _ = event_tx.send(AutopilotEvent::section_written(
                &node.id.to_string(),
                &node.title,
                word_count,
            ));

            let report = self
                .quality_service
                .review_section(&project, &node.title, &content)
                .await?;

            let _ = event_tx.send(AutopilotEvent::review_result(
                &node.title,
                report.score,
                report.passed,
                &report.issues,
            ));

            if !report.passed {
                tracing::warn!("章节 {} 审阅未通过: {:?}", node.title, report);
            }

            reports.push(report);
            completed_count += 1;

            let progress = (completed_count as f32 / total_nodes as f32) * 100.0;
            let _ = event_tx.send(AutopilotEvent::section_progress(
                &node.id.to_string(),
                &format!("整体进度"),
                completed_count as u64,
                total_nodes as u64,
                progress,
                session.token_used,
            ));

            save_checkpoint(session, &reports);
            self.session_repo.update_session(session).await?;
        }

        Ok(reports)
    }

    /// 将会话标记为错误状态
    async fn set_session_error(&self, session: &mut AutopilotSession) {
        session.status = SessionStatus::Paused;
        session.current_phase = AutopilotPhase::Idle;
        session.updated_at = chrono::Utc::now();
        let _ = self.session_repo.update_session(session).await;
    }
}

/// 熔断器状态快照
#[derive(Clone, Debug, serde::Serialize)]
pub struct CircuitBreakerStatus {
    pub error_count: u32,
    pub threshold: u32,
    pub is_open: bool,
    pub is_running: bool,
}

/// 保存断点快照
fn save_checkpoint(session: &mut AutopilotSession, _reports: &[QualityReport]) {
    let checkpoint = Checkpoint {
        session_id: session.id,
        phase: session.current_phase.clone(),
        completed_sections: vec![],
        last_section_id: session.current_section_id,
        updated_at: chrono::Utc::now(),
    };

    session.checkpoint_data =
        Some(serde_json::to_string(&checkpoint).unwrap_or_default());
    session.updated_at = chrono::Utc::now();
}