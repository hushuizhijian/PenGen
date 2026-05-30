use pengen_application::autopilot::AutopilotService;
use pengen_application::autopilot::AutopilotEvent;
use pengen_application::citation::CitationService;
use pengen_application::knowledge::KnowledgeService;
use pengen_application::outline::OutlineService;
use pengen_application::project::ProjectService;
use pengen_application::quality::QualityService;
use pengen_application::writing::WritingService;
use pengen_domain::traits::repository::LlmConfigRepository;
use pengen_infrastructure::llm::dynamic_adapter::DynamicLlmAdapter;
use pengen_infrastructure::llm::openai_adapter::OpenAiAdapter;
use pengen_infrastructure::persistence::autopilot_repo::SqliteAutopilotRepo;
use pengen_infrastructure::persistence::citation_repo::SqliteCitationRepo;
use pengen_infrastructure::persistence::knowledge_repo::SqliteKnowledgeRepo;
use pengen_infrastructure::persistence::llm_config_repo::SqliteLlmConfigRepo;
use pengen_infrastructure::persistence::project_repo::SqliteProjectRepo;
use pengen_infrastructure::vector_db::VectorDb;
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::{broadcast, Mutex};
use uuid::Uuid;

/// 应用全局状态 — 所有服务的聚合
#[derive(Clone)]
pub struct AppState {
    pub project_service: Arc<ProjectService>,
    pub outline_service: Arc<OutlineService>,
    pub writing_service: Arc<WritingService>,
    pub knowledge_service: Arc<KnowledgeService>,
    pub citation_service: Arc<CitationService>,
    pub quality_service: Arc<QualityService>,
    pub autopilot_service: Arc<AutopilotService>,
    pub _vector_db: Arc<VectorDb>,
    pub dynamic_llm: Arc<DynamicLlmAdapter>,
    pub llm_config_repo: Arc<dyn LlmConfigRepository>,
    /// 自动驾驶事件广播发送器，按 project_id 索引
    /// 后台任务写入 → SSE handler 读取
    pub autopilot_events: Arc<Mutex<HashMap<Uuid, broadcast::Sender<AutopilotEvent>>>>,
}

/// 初始化所有服务
pub async fn init_services() -> anyhow::Result<AppState> {
    let database_url =
        std::env::var("DATABASE_URL").unwrap_or_else(|_| "sqlite:pengen.db?mode=rwc".to_string());

    let pool = pengen_infrastructure::persistence::connection::create_pool(&database_url).await?;
    pengen_infrastructure::persistence::connection::run_migrations(&pool).await?;

    let llm_config_repo: Arc<dyn LlmConfigRepository> =
        Arc::new(SqliteLlmConfigRepo::new(pool.clone()));

    let (api_key, base_url, chat_model) = load_llm_credentials(llm_config_repo.clone()).await;

    let initial_adapter = Arc::new(OpenAiAdapter::new(
        api_key,
        base_url,
        &chat_model,
        "text-embedding-3-small",
    ));

    let dynamic_llm = Arc::new(DynamicLlmAdapter::new(initial_adapter));

    let project_repo = Arc::new(SqliteProjectRepo::new(pool.clone()));
    let knowledge_repo = Arc::new(SqliteKnowledgeRepo::new(pool.clone()));
    let citation_repo = Arc::new(SqliteCitationRepo::new(pool.clone()));
    let autopilot_repo = Arc::new(SqliteAutopilotRepo::new(pool.clone()));

    let lancedb_path = std::env::var("LANCEDB_PATH")
        .unwrap_or_else(|_| "data/lancedb".to_string());
    let vector_db = Arc::new(VectorDb::new(
        std::path::PathBuf::from(&lancedb_path),
        "knowledge_chunks",
    ));

    let project_service = Arc::new(ProjectService::new(project_repo.clone()));
    let outline_service = Arc::new(OutlineService::new(
        project_repo.clone(),
        dynamic_llm.clone(),
    ));
    let writing_service = Arc::new(WritingService::new(
        project_repo.clone(),
        dynamic_llm.clone(),
    ));
    let knowledge_service = Arc::new(KnowledgeService::new(
        knowledge_repo,
        dynamic_llm.clone(),
    ));
    let citation_service = Arc::new(CitationService::new(citation_repo));
    let quality_service = Arc::new(QualityService::new(dynamic_llm.clone()));

    let autopilot_service = Arc::new(AutopilotService::new(
        project_repo,
        autopilot_repo,
        outline_service.clone(),
        writing_service.clone(),
        quality_service.clone(),
    ));

    Ok(AppState {
        project_service,
        outline_service,
        writing_service,
        knowledge_service,
        citation_service,
        quality_service,
        autopilot_service,
        _vector_db: vector_db,
        dynamic_llm,
        llm_config_repo,
        autopilot_events: Arc::new(Mutex::new(HashMap::new())),
    })
}

/// 加载 LLM 凭证和模型名：优先 DB 持久化配置 → 环境变量 → 兜底占位符
async fn load_llm_credentials(
    config_repo: Arc<dyn LlmConfigRepository>,
) -> (String, String, String) {
    if let Ok(Some(config_json)) = config_repo.load_config_json().await {
        if let Ok(parsed) = serde_json::from_str::<serde_json::Value>(&config_json) {
            let profiles = parsed["profiles"].as_array();
            let active_id = parsed["active_profile_id"].as_str().unwrap_or("");
            if let Some(profiles) = profiles {
                let active = profiles.iter().find(|p| {
                    p.get("id").and_then(|v| v.as_str()) == Some(active_id)
                });
                if let Some(profile) = active {
                    let api_key = profile["api_key"].as_str().unwrap_or("").to_string();
                    let base_url = profile["base_url"].as_str().unwrap_or("").to_string();
                    let model = profile["model"].as_str().unwrap_or("deepseek-v4-pro").to_string();
                    if !api_key.is_empty() && !base_url.is_empty() {
                        tracing::info!("LLM 配置从数据库加载: provider={}, model={}", 
                            profile["provider"].as_str().unwrap_or("unknown"),
                            model);
                        return (api_key, base_url, model);
                    }
                }
            }
        }
    }

    let api_key = std::env::var("ARK_API_KEY")
        .or_else(|_| std::env::var("OPENAI_API_KEY"))
        .unwrap_or_else(|_| {
            tracing::warn!("未设置 LLM API Key，将使用占位符。请在 LLM 控制台配置有效的 Key。");
            "sk-xxx".to_string()
        });
    let base_url = std::env::var("ARK_BASE_URL")
        .or_else(|_| std::env::var("OPENAI_BASE_URL"))
        .unwrap_or_else(|_| "https://api.openai.com/v1".to_string());
    let model = std::env::var("LLM_MODEL")
        .unwrap_or_else(|_| "deepseek-v4-pro".to_string());

    tracing::info!("LLM 配置从环境变量加载: base_url={}, model={}", base_url, model);
    (api_key, base_url, model)
}