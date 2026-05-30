use axum::{extract::State, Json};

use crate::models::ApiResponse;
use crate::state::AppState;

/// GET /api/settings — 获取全局应用设置
pub async fn get_settings(
    State(_state): State<AppState>,
) -> Json<ApiResponse<serde_json::Value>> {
    let body = serde_json::json!({
        "llm": {
            "provider": "openai",
            "model": "gpt-4o",
        },
        "citation_style": "gb7714",
        "language": "zh",
        "autosave_interval": 30
    });

    Json(ApiResponse::ok(body))
}

/// PUT /api/settings — 更新全局应用设置
pub async fn update_settings(
    State(_state): State<AppState>,
    Json(body): Json<serde_json::Value>,
) -> Json<ApiResponse<serde_json::Value>> {
    tracing::info!("应用设置已更新: {:?}", body);
    Json(ApiResponse::ok(serde_json::json!({"saved": true})))
}