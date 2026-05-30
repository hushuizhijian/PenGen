mod builtin;
mod handlers;
mod models;
mod state;

use tower_http::cors::{Any, CorsLayer};
use tower_http::trace::TraceLayer;
use axum::extract::DefaultBodyLimit;

/// 构建完整的 Axum 应用（含所有路由和状态）
pub async fn build_app() -> anyhow::Result<axum::Router> {
    let app_state = state::init_services().await?;

    let cors = CorsLayer::new()
        .allow_origin(Any)
        .allow_methods(Any)
        .allow_headers(Any);

    let router = axum::Router::new()
        // 健康检查
        .route("/health", axum::routing::get(|| async { "OK" }))
        // 统计概览
        .route(
            "/api/stats/overview",
            axum::routing::get(handlers::project::get_stats_overview),
        )
        // 项目管理
        .route(
            "/api/projects",
            axum::routing::get(handlers::project::list_projects)
                .post(handlers::project::create_project),
        )
        .route(
            "/api/projects/{id}",
            axum::routing::get(handlers::project::get_project)
                .put(handlers::project::update_project)
                .delete(handlers::project::delete_project),
        )
        // 大纲
        .route(
            "/api/projects/{project_id}/outline",
            axum::routing::get(handlers::writing::get_outline)
                .put(handlers::writing::update_outline),
        )
        .route(
            "/api/projects/{project_id}/outline/generate",
            axum::routing::post(handlers::writing::generate_outline),
        )
        .route(
            "/api/projects/{project_id}/outline/node",
            axum::routing::post(handlers::writing::add_outline_node),
        )
        .route(
            "/api/projects/{project_id}/outline/node/{node_id}",
            axum::routing::delete(handlers::writing::delete_outline_node),
        )
        .route(
            "/api/projects/{project_id}/outline/node/{node_id}/rename",
            axum::routing::put(handlers::writing::rename_outline_node),
        )
        // 章节
        .route(
            "/api/projects/{project_id}/sections/{section_id}",
            axum::routing::get(handlers::writing::get_section)
                .put(handlers::writing::save_section),
        )
        .route(
            "/api/projects/{project_id}/sections/{section_id}/write",
            axum::routing::post(handlers::writing::write_section),
        )
        // 导出
        .route(
            "/api/projects/{project_id}/export",
            axum::routing::get(handlers::writing::export_project),
        )
        // 引用
        .route(
            "/api/projects/{project_id}/citations",
            axum::routing::get(handlers::writing::get_citations),
        )
        .route(
            "/api/projects/{project_id}/citations/style",
            axum::routing::put(handlers::writing::update_citation_style),
        )
        // 质量
        .route(
            "/api/projects/{project_id}/quality/report",
            axum::routing::get(handlers::writing::get_quality_report),
        )
        // 知识库
        .route(
            "/api/knowledge/upload",
            axum::routing::post(handlers::knowledge::upload_document),
        )
        .route(
            "/api/knowledge/documents",
            axum::routing::get(handlers::knowledge::list_documents)
                .post(handlers::knowledge::add_document),
        )
        .route(
            "/api/knowledge/documents/{id}",
            axum::routing::delete(handlers::knowledge::delete_document),
        )
        .route(
            "/api/knowledge/search",
            axum::routing::post(handlers::knowledge::search_documents),
        )
        // 知识库文件夹
        .route(
            "/api/knowledge/folders",
            axum::routing::get(handlers::knowledge::list_folders)
                .post(handlers::knowledge::create_folder),
        )
        .route(
            "/api/knowledge/folders/{id}",
            axum::routing::put(handlers::knowledge::rename_folder)
                .delete(handlers::knowledge::delete_folder),
        )
        .route(
            "/api/knowledge/documents/{id}/move",
            axum::routing::put(handlers::knowledge::move_document_to_folder),
        )
        // 设置
        .route(
            "/api/settings",
            axum::routing::get(handlers::settings::get_settings)
                .put(handlers::settings::update_settings),
        )
        // 自动驾驶
        .route(
            "/api/projects/{project_id}/autopilot/start",
            axum::routing::post(handlers::writing::start_autopilot),
        )
        .route(
            "/api/projects/{project_id}/autopilot/pause",
            axum::routing::post(handlers::writing::pause_autopilot),
        )
        .route(
            "/api/projects/{project_id}/autopilot/resume",
            axum::routing::post(handlers::writing::resume_autopilot),
        )
        .route(
            "/api/projects/{project_id}/autopilot/stream",
            axum::routing::get(handlers::writing::autopilot_sse),
        )
        .route(
            "/api/projects/{project_id}/autopilot/status",
            axum::routing::get(handlers::writing::check_autopilot_status),
        )
        .route(
            "/api/projects/{project_id}/autopilot/circuit-breaker",
            axum::routing::get(handlers::writing::get_circuit_breaker),
        )
        // 知识广场链接
        .route(
            "/api/projects/{project_id}/knowledge-links",
            axum::routing::get(handlers::project::list_project_links)
                .post(handlers::project::create_project_link),
        )
        .route(
            "/api/projects/{project_id}/knowledge-links/{id}",
            axum::routing::delete(handlers::project::delete_project_link),
        )
        // 文风模板 & 写作提示词
        .route(
            "/api/styles",
            axum::routing::get(handlers::project::list_styles),
        )
        .route(
            "/api/prompts",
            axum::routing::get(handlers::project::list_prompts),
        )
        // LLM 引擎
        .route(
            "/api/v1/llm/test",
            axum::routing::post(handlers::llm::test_llm),
        )
        .route(
            "/api/v1/llm/config",
            axum::routing::get(handlers::llm::get_llm_config)
                .put(handlers::llm::save_llm_config),
        )
        .layer(DefaultBodyLimit::max(50 * 1024 * 1024))
        .layer(TraceLayer::new_for_http())
        .layer(cors)
        .with_state(app_state);

    Ok(router)
}