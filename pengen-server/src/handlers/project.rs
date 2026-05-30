use axum::{extract::State, Json};
use uuid::Uuid;

use crate::builtin::{builtin_prompts, builtin_styles};
use crate::models::{
    ApiResponse, CreateProjectLinkRequest, CreateProjectRequest, ProjectLinkResponse,
    ProjectResponse, PromptTemplateResponse, StatsOverviewResponse, StyleTemplateResponse,
    UpdateProjectRequest,
};
use crate::state::AppState;

/// GET /api/projects — 获取所有项目
pub async fn list_projects(
    State(state): State<AppState>,
) -> Json<ApiResponse<Vec<ProjectResponse>>> {
    match state.project_service.list_projects().await {
        Ok(projects) => {
            let resp = projects
                .into_iter()
                .map(|p| ProjectResponse {
                    id: p.id,
                    title: p.title,
                    discipline: p.discipline.clone(),
                    citation_style: p.citation_style.as_str().to_string(),
                    target_word_count: p.target_word_count,
                    current_word_count: p.current_word_count,
                    status: format!("{:?}", p.status).to_lowercase(),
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

/// GET /api/stats/overview — 统计概览
pub async fn get_stats_overview(
    State(state): State<AppState>,
) -> Json<ApiResponse<StatsOverviewResponse>> {
    let projects = match state.project_service.list_projects().await {
        Ok(p) => p,
        Err(e) => {
            return Json(ApiResponse {
                success: false,
                data: None,
                message: e.to_string(),
            });
        }
    };

    let documents = match state.knowledge_service.list_documents().await {
        Ok(d) => d,
        Err(e) => {
            return Json(ApiResponse {
                success: false,
                data: None,
                message: e.to_string(),
            });
        }
    };

    let total_projects = projects.len();
    let active_projects = projects
        .iter()
        .filter(|p| {
            let s = format!("{:?}", p.status).to_lowercase();
            s == "drafting" || s == "writing" || s == "reviewing"
        })
        .count();
    let completed_projects = projects
        .iter()
        .filter(|p| {
            let s = format!("{:?}", p.status).to_lowercase();
            s == "completed"
        })
        .count();

    let total_words: u64 = projects
        .iter()
        .map(|p| p.current_word_count as u64)
        .sum();

    let recent_projects: Vec<ProjectResponse> = projects
        .into_iter()
        .take(5)
        .map(|p| ProjectResponse {
            id: p.id,
            title: p.title,
            discipline: p.discipline.clone(),
            citation_style: p.citation_style.as_str().to_string(),
            target_word_count: p.target_word_count,
            current_word_count: p.current_word_count,
            status: format!("{:?}", p.status).to_lowercase(),
        })
        .collect();

    Json(ApiResponse::ok(StatsOverviewResponse {
        total_projects,
        active_projects,
        completed_projects,
        total_words,
        knowledge_documents: documents.len(),
        recent_projects,
    }))
}

/// POST /api/projects — 创建新项目
pub async fn create_project(
    State(state): State<AppState>,
    Json(req): Json<CreateProjectRequest>,
) -> Json<ApiResponse<ProjectResponse>> {
    let citation_style =
        pengen_domain::project::value_objects::CitationStyle::from_str(&req.citation_style)
            .unwrap_or(pengen_domain::project::value_objects::CitationStyle::Gb7714);

    match state
        .project_service
        .create_project(req.title, citation_style, req.target_word_count, req.discipline)
        .await
    {
        Ok(p) => Json(ApiResponse::ok(ProjectResponse {
            id: p.id,
            title: p.title,
            discipline: p.discipline.clone(),
            citation_style: p.citation_style.as_str().to_string(),
            target_word_count: p.target_word_count,
            current_word_count: p.current_word_count,
            status: format!("{:?}", p.status).to_lowercase(),
        })),
        Err(e) => Json(ApiResponse {
            success: false,
            data: None,
            message: e.to_string(),
        }),
    }
}

/// GET /api/projects/:id — 获取项目详情
pub async fn get_project(
    State(state): State<AppState>,
    axum::extract::Path(id): axum::extract::Path<Uuid>,
) -> Json<ApiResponse<ProjectResponse>> {
    match state.project_service.get_project(&id).await {
        Ok(Some(p)) => Json(ApiResponse::ok(ProjectResponse {
            id: p.id,
            title: p.title,
            discipline: p.discipline.clone(),
            citation_style: p.citation_style.as_str().to_string(),
            target_word_count: p.target_word_count,
            current_word_count: p.current_word_count,
            status: format!("{:?}", p.status).to_lowercase(),
        })),
        Ok(None) => Json(ApiResponse {
            success: false,
            data: None,
            message: "项目不存在".to_string(),
        }),
        Err(e) => Json(ApiResponse {
            success: false,
            data: None,
            message: e.to_string(),
        }),
    }
}

/// DELETE /api/projects/:id — 删除项目
pub async fn delete_project(
    State(state): State<AppState>,
    axum::extract::Path(id): axum::extract::Path<Uuid>,
) -> Json<ApiResponse<()>> {
    match state.project_service.delete_project(&id).await {
        Ok(()) => Json(ApiResponse::ok(())),
        Err(e) => Json(ApiResponse {
            success: false,
            data: None,
            message: e.to_string(),
        }),
    }
}

/// PUT /api/projects/{id} — 更新项目
pub async fn update_project(
    State(state): State<AppState>,
    axum::extract::Path(id): axum::extract::Path<Uuid>,
    Json(req): Json<UpdateProjectRequest>,
) -> Json<ApiResponse<ProjectResponse>> {
    let mut project = match state.project_service.get_project(&id).await {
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

    if let Some(title) = req.title {
        project.title = title;
    }
    if let Some(abstract_text) = req.abstract_text {
        project.abstract_text = Some(abstract_text);
    }
    if let Some(keywords) = req.keywords {
        project.keywords = keywords;
    }
    if let Some(discipline) = req.discipline {
        project.discipline = Some(discipline);
    }
    if let Some(style) = req.citation_style {
        if let Some(cs) = pengen_domain::project::value_objects::CitationStyle::from_str(&style) {
            project.citation_style = cs;
        }
    }
    if let Some(wc) = req.target_word_count {
        project.target_word_count = wc;
    }

    match state.project_service.update_project(&project).await {
        Ok(()) => Json(ApiResponse::ok(ProjectResponse {
            id: project.id,
            title: project.title,
            discipline: project.discipline.clone(),
            citation_style: project.citation_style.as_str().to_string(),
            target_word_count: project.target_word_count,
            current_word_count: project.current_word_count,
            status: format!("{:?}", project.status).to_lowercase(),
        })),
        Err(e) => Json(ApiResponse {
            success: false,
            data: None,
            message: e.to_string(),
        }),
    }
}

// ── 知识广场链接 ──

/// GET /api/projects/{project_id}/knowledge-links — 列出项目的知识链接
pub async fn list_project_links(
    State(state): State<AppState>,
    axum::extract::Path(project_id): axum::extract::Path<Uuid>,
) -> Json<ApiResponse<Vec<ProjectLinkResponse>>> {
    match state.project_service.list_knowledge_links(&project_id).await {
        Ok(links) => {
            let resp = links
                .into_iter()
                .map(|l| ProjectLinkResponse {
                    id: l.id,
                    resource_id: l.resource_id,
                    resource_name: l.resource_name,
                    link_type: match l.link_type {
                        pengen_domain::project::entities::KnowledgeLinkType::Knowledge => "knowledge",
                        pengen_domain::project::entities::KnowledgeLinkType::Style => "style",
                        pengen_domain::project::entities::KnowledgeLinkType::Prompt => "prompt",
                    }.to_string(),
                    created_at: l.created_at.to_rfc3339(),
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

/// POST /api/projects/{project_id}/knowledge-links — 创建知识链接
pub async fn create_project_link(
    State(state): State<AppState>,
    axum::extract::Path(project_id): axum::extract::Path<Uuid>,
    Json(req): Json<CreateProjectLinkRequest>,
) -> Json<ApiResponse<ProjectLinkResponse>> {
    let link_type = match req.link_type.as_str() {
        "style" => pengen_domain::project::entities::KnowledgeLinkType::Style,
        "prompt" => pengen_domain::project::entities::KnowledgeLinkType::Prompt,
        _ => pengen_domain::project::entities::KnowledgeLinkType::Knowledge,
    };

    match state
        .project_service
        .create_knowledge_link(&project_id, &req.resource_id, req.resource_name.as_deref().unwrap_or(""), link_type)
        .await
    {
        Ok(link) => Json(ApiResponse::ok(ProjectLinkResponse {
            id: link.id,
            resource_id: link.resource_id,
            resource_name: link.resource_name,
            link_type: req.link_type,
            created_at: link.created_at.to_rfc3339(),
        })),
        Err(e) => Json(ApiResponse {
            success: false,
            data: None,
            message: e.to_string(),
        }),
    }
}

/// DELETE /api/projects/{project_id}/knowledge-links/{id} — 删除知识链接
pub async fn delete_project_link(
    State(state): State<AppState>,
    axum::extract::Path((_project_id, id)): axum::extract::Path<(Uuid, Uuid)>,
) -> Json<ApiResponse<()>> {
    match state.project_service.delete_knowledge_link(&id).await {
        Ok(()) => Json(ApiResponse::ok(())),
        Err(e) => Json(ApiResponse {
            success: false,
            data: None,
            message: e.to_string(),
        }),
    }
}

/// GET /api/styles — 获取所有内嵌文风模板
pub async fn list_styles() -> Json<ApiResponse<Vec<StyleTemplateResponse>>> {
    let styles: Vec<StyleTemplateResponse> = builtin_styles()
        .into_iter()
        .map(|s| StyleTemplateResponse {
            id: s.id,
            name: s.name,
            description: s.description,
        })
        .collect();
    Json(ApiResponse::ok(styles))
}

/// GET /api/prompts — 获取所有内嵌写作提示词
pub async fn list_prompts() -> Json<ApiResponse<Vec<PromptTemplateResponse>>> {
    let prompts: Vec<PromptTemplateResponse> = builtin_prompts()
        .into_iter()
        .map(|p| PromptTemplateResponse {
            id: p.id,
            name: p.name,
            description: p.description,
        })
        .collect();
    Json(ApiResponse::ok(prompts))
}