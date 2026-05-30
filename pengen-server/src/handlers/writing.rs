use axum::{
    extract::State,
    http::header,
    response::{sse::{Event, Sse}, Response},
    Json,
};
use futures::stream::Stream;
use std::convert::Infallible;
use tokio::sync::broadcast;
use uuid::Uuid;

use crate::models::{
    AddOutlineNodeRequest, ApiResponse, AutopilotProgressResponse, CitationItemResponse,
    CircuitBreakerResponse, OutlineNodeResponse, RenameOutlineNodeRequest,
    SaveSectionRequest, SectionDataResponse, UpdateOutlineRequest,
};
use crate::state::AppState;
use pengen_application::autopilot::AutopilotEvent;

fn session_to_response(session: &pengen_domain::autopilot::entities::AutopilotSession) -> AutopilotProgressResponse {
    AutopilotProgressResponse {
        session_id: session.id,
        status: format!("{:?}", session.status).to_lowercase(),
        current_phase: format!("{:?}", session.current_phase).to_lowercase(),
        current_section: session.current_section_id.map(|id| id.to_string()),
        token_used: session.token_used,
        error_count: session.error_count,
        completed_sections: None,
        total_sections: None,
        progress_percent: None,
    }
}

/// POST /api/projects/{project_id}/autopilot/start — 启动自动驾驶
/// 创建会话后立即在后台 tokio 任务中运行完整的自动驾驶循环
pub async fn start_autopilot(
    State(state): State<AppState>,
    axum::extract::Path(project_id): axum::extract::Path<Uuid>,
) -> Json<ApiResponse<AutopilotProgressResponse>> {
    let session = match state.autopilot_service.start_session(project_id).await {
        Ok(s) => s,
        Err(e) => {
            return Json(ApiResponse {
                success: false,
                data: None,
                message: e.to_string(),
            });
        }
    };

    let project = match state.project_service.get_project(&project_id).await {
        Ok(Some(p)) => p,
        Ok(None) => {
            return Json(ApiResponse {
                success: false,
                data: None,
                message: "项目不存在".to_string(),
            });
        }
        Err(e) => {
            return Json(ApiResponse {
                success: false,
                data: None,
                message: e.to_string(),
            });
        }
    };

    let (event_tx, _) = broadcast::channel::<AutopilotEvent>(16);
    let event_tx_for_sse = event_tx.clone();

    {
        let mut map = state.autopilot_events.lock().await;
        map.insert(project_id, event_tx_for_sse);
    }

    let autopilot_arc = state.autopilot_service.clone();
    let title = project.title.clone();
    let discipline = project.discipline.clone();
    let pid = project_id;
    let cleanup_map = state.autopilot_events.clone();

    tokio::spawn(async move {
        autopilot_arc
            .run_autopilot_loop(pid, title, discipline, event_tx)
            .await;
        let mut map = cleanup_map.lock().await;
        map.remove(&pid);
        tracing::info!("自动驾驶会话清理完成: {}", pid);
    });

    Json(ApiResponse::ok(session_to_response(&session)))
}

/// GET /api/projects/{project_id}/quality/report — 获取质量审阅报告
pub async fn get_quality_report(
    State(state): State<AppState>,
    axum::extract::Path(project_id): axum::extract::Path<Uuid>,
) -> Json<ApiResponse<Vec<pengen_application::quality::QualityReport>>> {
    let project = match state.project_service.get_project(&project_id).await {
        Ok(Some(p)) => p,
        Ok(None) => {
            return Json(ApiResponse {
                success: false,
                data: None,
                message: "项目不存在".to_string(),
            });
        }
        Err(e) => {
            return Json(ApiResponse {
                success: false,
                data: None,
                message: e.to_string(),
            });
        }
    };

    let nodes = match state.outline_service.get_outline(&project_id).await {
        Ok(n) => n,
        Err(e) => {
            return Json(ApiResponse {
                success: false,
                data: None,
                message: e.to_string(),
            });
        }
    };

    let sections: Vec<(String, String)> = nodes
        .into_iter()
        .filter_map(|n| {
            n.content.map(|c| (n.title, c))
        })
        .collect();

    if sections.is_empty() {
        return Json(ApiResponse {
            success: false,
            data: None,
            message: "暂无已生成的章节内容，无法生成质量报告".to_string(),
        });
    }

    match state.quality_service.review_full(&project, &sections).await {
        Ok(reports) => Json(ApiResponse::ok(reports)),
        Err(e) => Json(ApiResponse {
            success: false,
            data: None,
            message: e.to_string(),
        }),
    }
}

/// GET /api/projects/{project_id}/export — 导出整个作品
/// 将项目标题、摘要、关键词、各章节内容组装为完整 Markdown 文档并下载
pub async fn export_project(
    State(state): State<AppState>,
    axum::extract::Path(project_id): axum::extract::Path<Uuid>,
) -> Response {
    let project = match state.project_service.get_project(&project_id).await {
        Ok(Some(p)) => p,
        _ => {
            return Response::builder()
                .status(404)
                .header(header::CONTENT_TYPE, "text/plain; charset=utf-8")
                .body(axum::body::Body::from("项目不存在"))
                .unwrap();
        }
    };

    let nodes = match state.outline_service.get_outline(&project_id).await {
        Ok(n) => n,
        Err(_) => vec![],
    };

    let mut md = String::new();

    // 论文标题
    md.push_str(&format!("# {}\n\n", project.title));

    // 摘要
    if let Some(ref abs) = project.abstract_text {
        if !abs.trim().is_empty() {
            md.push_str("## 摘要\n\n");
            md.push_str(abs);
            md.push_str("\n\n");
        }
    }

    // 关键词
    if !project.keywords.is_empty() {
        md.push_str("**关键词**：");
        md.push_str(&project.keywords.join("；"));
        md.push_str("\n\n");
    }

    // 学科与引用格式元信息
    if let Some(ref disc) = project.discipline {
        md.push_str(&format!("*学科领域：{}*  \n", disc));
    }
    md.push_str(&format!("*引用格式：{}*  \n", project.citation_style.as_str()));
    md.push_str("\n---\n\n");

    // 按大纲层级输出章节
    let mut nodes_sorted = nodes.clone();
    nodes_sorted.sort_by_key(|n| n.sort_order);

    let mut last_level: u8 = 0;

    for node in &nodes_sorted {
        // 只在有内容或者是顶层节点时输出
        let has_content = node.content.as_ref().map(|c| !c.trim().is_empty()).unwrap_or(false);

        if !has_content && node.level > 1 {
            // 跳过无内容的子节点
            continue;
        }

        // 生成标题（按层级）
        let heading_prefix = "#".repeat(node.level as usize + 1);
        md.push_str(&format!("\n{} {}\n\n", heading_prefix, node.title));

        // 正文内容
        if let Some(ref content) = node.content {
            if !content.trim().is_empty() {
                md.push_str(content);
                md.push_str("\n\n");
            }
        }

        last_level = node.level;
    }

    // 统计信息
    let completed = nodes.iter().filter(|n| n.status == pengen_domain::project::value_objects::OutlineNodeStatus::Done).count();
    let total = nodes.len();
    md.push_str("---\n\n");
    md.push_str(&format!(
        "*由 PenGen 自动生成 | 完成章节 {}/{} | 目标字数 {} | 当前字数 {}*\n",
        completed, total, project.target_word_count, project.current_word_count
    ));

    // 文件名安全处理
    let safe_filename = project.title
        .chars()
        .map(|c| if c.is_alphanumeric() || c == '-' || c == '_' || c == ' ' || matches!(c, '\u{4e00}'..='\u{9fff}') { c } else { '_' })
        .collect::<String>();
    let filename = format!("{}.md", safe_filename.trim());

    Response::builder()
        .header(header::CONTENT_TYPE, "text/markdown; charset=utf-8")
        .header(
            header::CONTENT_DISPOSITION,
            format!("attachment; filename=\"{}\"", filename),
        )
        .body(axum::body::Body::from(md))
        .unwrap()
}

/// GET /api/projects/{project_id}/sections/{section_id} — 获取章节数据
pub async fn get_section(
    State(state): State<AppState>,
    axum::extract::Path((project_id, section_id)): axum::extract::Path<(Uuid, Uuid)>,
) -> Json<ApiResponse<SectionDataResponse>> {
    match state.writing_service.get_section(&project_id, &section_id).await {
        Ok(Some(node)) => Json(ApiResponse::ok(SectionDataResponse {
            id: node.id,
            title: node.title,
            level: node.level,
            content: node.content,
            status: format!("{:?}", node.status).to_lowercase(),
            citations: vec![],
        })),
        Ok(None) => Json(ApiResponse {
            success: false,
            data: None,
            message: "章节不存在".to_string(),
        }),
        Err(e) => Json(ApiResponse {
            success: false,
            data: None,
            message: e.to_string(),
        }),
    }
}

/// PUT /api/projects/{project_id}/sections/{section_id} — 保存章节内容
pub async fn save_section(
    State(state): State<AppState>,
    axum::extract::Path((project_id, section_id)): axum::extract::Path<(Uuid, Uuid)>,
    Json(req): Json<SaveSectionRequest>,
) -> Json<ApiResponse<()>> {
    match state
        .writing_service
        .save_section_content(&project_id, &section_id, req.content)
        .await
    {
        Ok(()) => Json(ApiResponse::ok(())),
        Err(e) => Json(ApiResponse {
            success: false,
            data: None,
            message: e.to_string(),
        }),
    }
}

/// POST /api/projects/{project_id}/sections/{section_id}/write — 触发章节生成
pub async fn write_section(
    State(state): State<AppState>,
    axum::extract::Path((project_id, section_id)): axum::extract::Path<(Uuid, Uuid)>,
) -> Json<ApiResponse<SectionDataResponse>> {
    match state.writing_service.write_section(&project_id, &section_id).await {
        Ok(node) => Json(ApiResponse::ok(SectionDataResponse {
            id: node.id,
            title: node.title,
            level: node.level,
            content: node.content,
            status: format!("{:?}", node.status).to_lowercase(),
            citations: vec![],
        })),
        Err(e) => Json(ApiResponse {
            success: false,
            data: None,
            message: e.to_string(),
        }),
    }
}

/// GET /api/projects/{project_id}/citations — 获取引用列表
pub async fn get_citations(
    State(state): State<AppState>,
    axum::extract::Path(project_id): axum::extract::Path<Uuid>,
) -> Json<ApiResponse<Vec<CitationItemResponse>>> {
    match state.citation_service.list_citations(&project_id).await {
        Ok(entries) => {
            let resp = entries
                .into_iter()
                .map(|e| CitationItemResponse {
                    id: e.id,
                    formatted_text: e.formatted_text,
                    authors: e.authors.join(", "),
                    year: e.year,
                    title: e.title,
                    journal: e.journal,
                    doi: e.doi,
                    url: e.url,
                })
                .collect();
            Json(ApiResponse::ok(resp))
        }
        Err(e) => Json(ApiResponse {
            success: false,
            data: None,
            message: e.to_string(),
        }),
    }
}

/// PUT /api/projects/{project_id}/citations/style — 更新引用风格
pub async fn update_citation_style(
    State(state): State<AppState>,
    axum::extract::Path(project_id): axum::extract::Path<Uuid>,
    Json(body): Json<serde_json::Value>,
) -> Json<ApiResponse<Vec<CitationItemResponse>>> {
    let style_str = body
        .get("citation_style")
        .and_then(|v| v.as_str())
        .unwrap_or("gb7714");

    let citation_style = pengen_domain::project::value_objects::CitationStyle::from_str(style_str)
        .unwrap_or(pengen_domain::project::value_objects::CitationStyle::Gb7714);

    if let Err(e) = state
        .citation_service
        .reformat_all(&project_id, &citation_style)
        .await
    {
        return Json(ApiResponse {
            success: false,
            data: None,
            message: e.to_string(),
        });
    }

    match state.citation_service.list_citations(&project_id).await {
        Ok(entries) => {
            let resp = entries
                .into_iter()
                .map(|e| CitationItemResponse {
                    id: e.id,
                    formatted_text: e.formatted_text,
                    authors: e.authors.join(", "),
                    year: e.year,
                    title: e.title,
                    journal: e.journal,
                    doi: e.doi,
                    url: e.url,
                })
                .collect();
            Json(ApiResponse::ok(resp))
        }
        Err(e) => Json(ApiResponse {
            success: false,
            data: None,
            message: e.to_string(),
        }),
    }
}

/// POST /api/projects/{project_id}/outline/generate — 自动生成大纲
pub async fn generate_outline(
    State(state): State<AppState>,
    axum::extract::Path(project_id): axum::extract::Path<Uuid>,
) -> Json<ApiResponse<Vec<OutlineNodeResponse>>> {
    let project = match state.project_service.get_project(&project_id).await {
        Ok(Some(p)) => p,
        Ok(None) => {
            return Json(ApiResponse {
                success: false,
                data: None,
                message: "项目不存在".to_string(),
            });
        }
        Err(e) => {
            return Json(ApiResponse {
                success: false,
                data: None,
                message: e.to_string(),
            });
        }
    };

    match state
        .outline_service
        .generate_outline(
            &project_id,
            &project.title,
            project.discipline.as_deref(),
            &project.citation_style,
        )
        .await
    {
        Ok(nodes) => {
            let resp = nodes
                .into_iter()
                .map(|n| OutlineNodeResponse {
                    id: n.id,
                    title: n.title,
                    level: n.level,
                    parent_id: n.parent_id,
                    status: format!("{:?}", n.status).to_lowercase(),
                    content: n.content,
                    argument_summary: n.argument_summary.clone(),
                })
                .collect();
            Json(ApiResponse::ok(resp))
        }
        Err(e) => Json(ApiResponse {
            success: false,
            data: None,
            message: e.to_string(),
        }),
    }
}

/// PUT /api/projects/{project_id}/outline — 更新大纲
pub async fn update_outline(
    State(state): State<AppState>,
    axum::extract::Path(project_id): axum::extract::Path<Uuid>,
    Json(req): Json<UpdateOutlineRequest>,
) -> Json<ApiResponse<Vec<OutlineNodeResponse>>> {
    let now = chrono::Utc::now();
    let nodes: Vec<pengen_domain::project::entities::OutlineNode> = req
        .nodes
        .into_iter()
        .enumerate()
        .map(|(idx, item)| {
            pengen_domain::project::entities::OutlineNode {
                id: item.id.unwrap_or_else(Uuid::new_v4),
                project_id,
                parent_id: item.parent_id,
                title: item.title,
                level: item.level,
                argument_summary: None,
                estimated_citations: 0,
                sort_order: item.sort_order.unwrap_or(idx as i32),
                status: item
                    .status
                    .as_deref()
                    .and_then(|s| match s {
                        "writing" => {
                            Some(pengen_domain::project::value_objects::OutlineNodeStatus::Writing)
                        }
                        "done" => {
                            Some(pengen_domain::project::value_objects::OutlineNodeStatus::Done)
                        }
                        _ => {
                            Some(pengen_domain::project::value_objects::OutlineNodeStatus::Pending)
                        }
                    })
                    .unwrap_or(pengen_domain::project::value_objects::OutlineNodeStatus::Pending),
                content: item.content,
                created_at: now,
                updated_at: now,
            }
        })
        .collect();

    match state.outline_service.replace_outline(&project_id, &nodes).await {
        Ok(saved) => {
            let resp = saved
                .into_iter()
                .map(|n| OutlineNodeResponse {
                    id: n.id,
                    title: n.title,
                    level: n.level,
                    parent_id: n.parent_id,
                    status: format!("{:?}", n.status).to_lowercase(),
                    content: n.content,
                    argument_summary: n.argument_summary.clone(),
                })
                .collect();
            Json(ApiResponse::ok(resp))
        }
        Err(e) => Json(ApiResponse {
            success: false,
            data: None,
            message: e.to_string(),
        }),
    }
}

/// POST /api/projects/{project_id}/outline/node — 添加大纲节点
pub async fn add_outline_node(
    State(state): State<AppState>,
    axum::extract::Path(project_id): axum::extract::Path<Uuid>,
    Json(req): Json<AddOutlineNodeRequest>,
) -> Json<ApiResponse<OutlineNodeResponse>> {
    match state.outline_service.add_node(
        &project_id,
        &req.title,
        req.parent_id.as_ref(),
        req.level,
    ).await {
        Ok(node) => Json(ApiResponse::ok(OutlineNodeResponse {
            id: node.id,
            title: node.title,
            level: node.level,
            parent_id: node.parent_id,
            status: format!("{:?}", node.status).to_lowercase(),
            content: node.content,
            argument_summary: node.argument_summary.clone(),
        })),
        Err(e) => Json(ApiResponse {
            success: false,
            data: None,
            message: e.to_string(),
        }),
    }
}

/// DELETE /api/projects/{project_id}/outline/node/{node_id} — 删除大纲节点
pub async fn delete_outline_node(
    State(state): State<AppState>,
    axum::extract::Path((project_id, node_id)): axum::extract::Path<(Uuid, Uuid)>,
) -> Json<ApiResponse<Vec<OutlineNodeResponse>>> {
    tracing::info!(
        "🔥 DELETE 大纲节点 handler 被调用: project={}, node={}",
        project_id,
        node_id
    );

    if let Err(e) = state.outline_service.delete_node(&project_id, &node_id).await {
        return Json(ApiResponse {
            success: false,
            data: None,
            message: e.to_string(),
        });
    }

    match state.outline_service.get_outline(&project_id).await {
        Ok(nodes) => {
            let resp = nodes
                .into_iter()
                .map(|n| OutlineNodeResponse {
                    id: n.id,
                    title: n.title,
                    level: n.level,
                    parent_id: n.parent_id,
                    status: format!("{:?}", n.status).to_lowercase(),
                    content: n.content,
                    argument_summary: n.argument_summary.clone(),
                })
                .collect();
            Json(ApiResponse::ok(resp))
        }
        Err(e) => Json(ApiResponse {
            success: false,
            data: None,
            message: e.to_string(),
        }),
    }
}

/// PUT /api/projects/{project_id}/outline/node/{node_id}/rename — 重命名大纲节点
pub async fn rename_outline_node(
    State(state): State<AppState>,
    axum::extract::Path((project_id, node_id)): axum::extract::Path<(Uuid, Uuid)>,
    Json(req): Json<RenameOutlineNodeRequest>,
) -> Json<ApiResponse<OutlineNodeResponse>> {
    match state.outline_service.rename_node(&project_id, &node_id, &req.title).await {
        Ok(node) => Json(ApiResponse::ok(OutlineNodeResponse {
            id: node.id,
            title: node.title,
            level: node.level,
            parent_id: node.parent_id,
            status: format!("{:?}", node.status).to_lowercase(),
            content: node.content,
            argument_summary: node.argument_summary.clone(),
        })),
        Err(e) => Json(ApiResponse {
            success: false,
            data: None,
            message: e.to_string(),
        }),
    }
}

/// POST /api/projects/{project_id}/autopilot/pause — 暂停自动驾驶
pub async fn pause_autopilot(
    State(state): State<AppState>,
    axum::extract::Path(project_id): axum::extract::Path<Uuid>,
) -> Json<ApiResponse<AutopilotProgressResponse>> {
    match state.autopilot_service.pause_session(&project_id).await {
        Ok(session) => Json(ApiResponse::ok(session_to_response(&session))),
        Err(e) => Json(ApiResponse {
            success: false,
            data: None,
            message: e.to_string(),
        }),
    }
}

/// POST /api/projects/{project_id}/autopilot/resume — 恢复自动驾驶
pub async fn resume_autopilot(
    State(state): State<AppState>,
    axum::extract::Path(project_id): axum::extract::Path<Uuid>,
) -> Json<ApiResponse<AutopilotProgressResponse>> {
    match state.autopilot_service.resume_session(&project_id).await {
        Ok(session) => Json(ApiResponse::ok(session_to_response(&session))),
        Err(e) => Json(ApiResponse {
            success: false,
            data: None,
            message: e.to_string(),
        }),
    }
}

/// GET /api/projects/{project_id}/autopilot/status — 查询自动驾驶状态
/// 用于刷新网页后恢复 UI 状态
pub async fn check_autopilot_status(
    State(state): State<AppState>,
    axum::extract::Path(project_id): axum::extract::Path<Uuid>,
) -> Json<ApiResponse<AutopilotProgressResponse>> {
    let session = match state.autopilot_service.find_session(&project_id).await {
        Ok(Some(s)) => s,
        Ok(None) => {
            return Json(ApiResponse {
                success: true,
                data: Some(AutopilotProgressResponse {
                    session_id: Uuid::nil(),
                    status: "not_started".to_string(),
                    current_phase: "idle".to_string(),
                    current_section: None,
                    token_used: 0,
                    error_count: 0,
                    completed_sections: None,
                    total_sections: None,
                    progress_percent: None,
                }),
                message: "no active session".to_string(),
            });
        }
        Err(e) => {
            return Json(ApiResponse {
                success: false,
                data: None,
                message: e.to_string(),
            });
        }
    };

    let nodes = state.outline_service.get_outline(&project_id).await
        .unwrap_or_default();
    let total = nodes.len();
    let completed = nodes.iter()
        .filter(|n| {
            let s = format!("{:?}", n.status).to_lowercase();
            s == "done"
        })
        .count();
    let progress = if total > 0 {
        Some((completed as f32 / total as f32) * 100.0)
    } else {
        None
    };

    Json(ApiResponse::ok(AutopilotProgressResponse {
        session_id: session.id,
        status: format!("{:?}", session.status).to_lowercase(),
        current_phase: format!("{:?}", session.current_phase).to_lowercase(),
        current_section: session.current_section_id.map(|id| id.to_string()),
        token_used: session.token_used,
        error_count: session.error_count,
        completed_sections: Some(completed),
        total_sections: Some(total),
        progress_percent: progress,
    }))
}

/// GET /api/projects/{project_id}/autopilot/circuit-breaker — 查询熔断器状态
pub async fn get_circuit_breaker(
    State(state): State<AppState>,
    axum::extract::Path(project_id): axum::extract::Path<Uuid>,
) -> Json<ApiResponse<CircuitBreakerResponse>> {
    match state.autopilot_service.get_circuit_breaker(&project_id).await {
        Ok(cb) => Json(ApiResponse::ok(CircuitBreakerResponse {
            error_count: cb.error_count,
            threshold: cb.threshold,
            is_open: cb.is_open,
            is_running: cb.is_running,
        })),
        Err(e) => Json(ApiResponse {
            success: false,
            data: None,
            message: e.to_string(),
        }),
    }
}

/// GET /api/projects/{project_id}/autopilot/stream — 自动驾驶 SSE 实时流
/// 订阅后台任务的 broadcast 通道，实时转发事件到前端
pub async fn autopilot_sse(
    State(state): State<AppState>,
    axum::extract::Path(project_id): axum::extract::Path<Uuid>,
) -> Sse<impl Stream<Item = Result<Event, Infallible>>> {
    let mut event_rx: Option<broadcast::Receiver<AutopilotEvent>> = {
        let map = state.autopilot_events.lock().await;
        map.get(&project_id).map(|tx| tx.subscribe())
    };

    let session = state
        .autopilot_service
        .find_session(&project_id)
        .await;

    let initialized = session.is_ok();

    let stream = async_stream::stream! {
        if !initialized {
            yield Ok(Event::default()
                .data(serde_json::json!({
                    "type": "error",
                    "data": { "message": "未找到活跃的自动驾驶会话" }
                }).to_string()));
            return;
        }

        if event_rx.is_none() {
            yield Ok(Event::default()
                .data(serde_json::json!({
                    "type": "error",
                    "data": { "message": "自动驾驶后台任务未启动" }
                }).to_string()));
            return;
        }

        let mut rx = event_rx.take().unwrap();

        loop {
            tokio::select! {
                recv_result = rx.recv() => {
                    match recv_result {
                        Ok(event) => {
                            let json_str = serde_json::to_string(&event).unwrap_or_default();
                            yield Ok(Event::default().data(json_str));
                        }
                        Err(broadcast::error::RecvError::Lagged(n)) => {
                            tracing::warn!("SSE 事件滞后 {} 条，跳过", n);
                            continue;
                        }
                        Err(broadcast::error::RecvError::Closed) => {
                            // 后台任务已结束，发送完成信号
                            yield Ok(Event::default()
                                .data(serde_json::json!({
                                    "type": "autopilot_closed",
                                    "message": "自动驾驶任务已结束",
                                    "data": {}
                                }).to_string()));
                            break;
                        }
                    }
                }
                // 防止客户端超时断连，每 15 秒心跳
                _ = tokio::time::sleep(std::time::Duration::from_secs(15)) => {
                    yield Ok(Event::default()
                        .data(serde_json::json!({
                            "type": "heartbeat",
                            "data": {}
                        }).to_string()));
                }
            }
        }
    };

    Sse::new(stream).keep_alive(
        axum::response::sse::KeepAlive::new()
            .interval(std::time::Duration::from_secs(15))
            .text("ping"),
    )
}

/// GET /api/projects/:project_id/outline — 获取大纲
pub async fn get_outline(
    State(state): State<AppState>,
    axum::extract::Path(project_id): axum::extract::Path<Uuid>,
) -> Json<ApiResponse<Vec<OutlineNodeResponse>>> {
    match state.outline_service.get_outline(&project_id).await {
        Ok(nodes) => {
            let resp = nodes
                .into_iter()
                .map(|n| OutlineNodeResponse {
                    id: n.id,
                    title: n.title,
                    level: n.level,
                    parent_id: n.parent_id,
                    status: format!("{:?}", n.status).to_lowercase(),
                    content: n.content,
                    argument_summary: n.argument_summary.clone(),
                })
                .collect();
            Json(ApiResponse::ok(resp))
        }
        Err(e) => Json(ApiResponse {
            success: false,
            data: None,
            message: e.to_string(),
        }),
    }
}