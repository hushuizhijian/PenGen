use axum::{extract::State, Json};

use crate::models::{
    ApiResponse, LLMConfigData, LLMConfigPayload, LLMConfigRequest, LLMProfileData,
    LLMRuntimeInfo, LLMTestRequest, LLMTestResponse, LLMTokenUsage,
};
use crate::state::AppState;
use pengen_infrastructure::llm::openai_adapter::OpenAiAdapter;
use std::sync::Arc;

/// POST /api/v1/llm/test — 测试 LLM 连接
pub async fn test_llm(
    _state: State<AppState>,
    Json(req): Json<LLMTestRequest>,
) -> Json<ApiResponse<LLMTestResponse>> {
    let chat_url = build_chat_url(&req.base_url);

    let body = serde_json::json!({
        "model": req.model,
        "messages": [
            { "role": "user", "content": req.prompt }
        ],
        "temperature": 0.7,
        "max_tokens": 1024,
        "stream": false,
    });

    let client = reqwest::Client::new();
    match client
        .post(&chat_url)
        .header("Authorization", format!("Bearer {}", req.api_key))
        .header("Content-Type", "application/json")
        .json(&body)
        .send()
        .await
    {
        Ok(resp) => {
            let status = resp.status();
            match resp.json::<serde_json::Value>().await {
                Ok(json) => {
                    if status.is_success() {
                        let content = json["choices"][0]["message"]["content"]
                            .as_str()
                            .unwrap_or("(空响应)")
                            .to_string();

                        let usage = json["usage"].as_object().map(|u| LLMTokenUsage {
                            prompt_tokens: u.get("prompt_tokens").and_then(|v| v.as_u64()).unwrap_or(0) as u32,
                            completion_tokens: u.get("completion_tokens").and_then(|v| v.as_u64()).unwrap_or(0) as u32,
                            total_tokens: u.get("total_tokens").and_then(|v| v.as_u64()).unwrap_or(0) as u32,
                        });

                        Json(ApiResponse::ok(LLMTestResponse {
                            response: content,
                            model: req.model,
                            token_usage: usage,
                        }))
                    } else {
                        let err_msg = json["error"]["message"]
                            .as_str()
                            .unwrap_or(&status.to_string())
                            .to_string();
                        Json(ApiResponse {
                            success: false,
                            data: None,
                            message: format!("LLM 返回错误 ({}): {}", status, err_msg),
                        })
                    }
                }
                Err(e) => Json(ApiResponse {
                    success: false,
                    data: None,
                    message: format!("解析 LLM 响应失败: {}", e),
                }),
            }
        }
        Err(e) => Json(ApiResponse {
            success: false,
            data: None,
            message: format!("无法连接到 LLM 服务: {}", e),
        }),
    }
}

/// GET /api/v1/llm/config — 获取 LLM 配置（优先 DB，回退 env）
pub async fn get_llm_config(
    State(state): State<AppState>,
) -> Json<ApiResponse<LLMConfigData>> {
    let (profiles, active_id, default_model) =
        load_config_from_db_or_env(&state).await;

    let active = profiles.iter().find(|p| p.id == active_id);
    let runtime = LLMRuntimeInfo {
        provider: active.map(|p| p.provider.clone()).unwrap_or_default(),
        model: active.map(|p| p.model.clone()).unwrap_or_default(),
        protocol: "openai".to_string(),
        using_mock: false,
        reason: None,
    };

    Json(ApiResponse::ok(LLMConfigData {
        config: LLMConfigPayload {
            profiles,
            active_profile_id: active_id,
            default_model,
        },
        runtime,
    }))
}

/// PUT /api/v1/llm/config — 保存 LLM 配置（持久化到 DB + 运行时热切换）
pub async fn save_llm_config(
    State(state): State<AppState>,
    Json(req): Json<LLMConfigRequest>,
) -> Json<ApiResponse<()>> {
    let config_json = match serde_json::to_string(&req) {
        Ok(json) => json,
        Err(e) => {
            return Json(ApiResponse {
                success: false,
                data: None,
                message: format!("序列化配置失败: {}", e),
            });
        }
    };

    if let Err(e) = state.llm_config_repo.save_config_json(&config_json).await {
        tracing::error!("持久化 LLM 配置失败: {}", e);
        return Json(ApiResponse {
            success: false,
            data: None,
            message: format!("保存配置失败: {}", e),
        });
    }

    hot_swap_active_profile(&state, &req).await;

    tracing::info!("LLM 配置已持久化并热切换");
    Json(ApiResponse::ok(()))
}

/// 从 DB 或 env 加载配置
async fn load_config_from_db_or_env(
    state: &AppState,
) -> (Vec<LLMProfileData>, String, String) {
    if let Ok(Some(config_json)) = state.llm_config_repo.load_config_json().await {
        if let Ok(req) = serde_json::from_str::<LLMConfigRequest>(&config_json) {
            return (
                req.profiles,
                req.active_profile_id,
                req.default_model,
            );
        }
    }

    let env_profile = env_llm_profile();
    let id = env_profile.id.clone();
    (vec![env_profile], id.clone(), id)
}

/// 热切换：根据当前活跃档案更新 DynamicLlmAdapter
async fn hot_swap_active_profile(state: &AppState, req: &LLMConfigRequest) {
    let active = req
        .profiles
        .iter()
        .find(|p| p.id == req.active_profile_id);

    if let Some(profile) = active {
        if !profile.api_key.is_empty() && !profile.base_url.is_empty() {
            let chat_model = if profile.model.is_empty() {
                "deepseek-v4-pro".to_string()
            } else {
                profile.model.clone()
            };
            let new_adapter = Arc::new(OpenAiAdapter::new(
                profile.api_key.clone(),
                profile.base_url.clone(),
                &chat_model,
                "text-embedding-3-small",
            ));
            state.dynamic_llm.swap(new_adapter);
            tracing::info!(
                "LLM 适配器已热切换到: provider={}, model={}",
                profile.provider,
                chat_model
            );
        }
    }
}

/// 从环境变量构造默认 LLM 档案
fn env_llm_profile() -> LLMProfileData {
    let api_key = std::env::var("ARK_API_KEY")
        .or_else(|_| std::env::var("OPENAI_API_KEY"))
        .unwrap_or_default();
    let base_url = std::env::var("ARK_BASE_URL")
        .or_else(|_| std::env::var("OPENAI_BASE_URL"))
        .unwrap_or_else(|_| "https://api.openai.com/v1".to_string());

    LLMProfileData {
        id: "env_default".to_string(),
        name: "环境变量默认".to_string(),
        provider: "openai".to_string(),
        api_key,
        base_url: base_url.clone(),
        model: std::env::var("LLM_MODEL").unwrap_or_else(|_| "deepseek-v4-pro".to_string()),
        temperature: 0.7,
        max_tokens: 8192,
        is_active: true,
    }
}

/// 构建 chat/completions URL
fn build_chat_url(base_url: &str) -> String {
    if base_url.ends_with("/v1") {
        format!("{}/chat/completions", base_url)
    } else {
        format!("{}/v1/chat/completions", base_url)
    }
}