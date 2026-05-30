use serde::{Deserialize, Serialize};
use uuid::Uuid;

// ── 项目相关 DTO ──

/// 创建项目请求
#[derive(Debug, Deserialize)]
pub struct CreateProjectRequest {
    pub title: String,
    #[serde(default = "default_citation_style")]
    pub citation_style: String,
    #[serde(default = "default_word_count")]
    pub target_word_count: u32,
    pub discipline: Option<String>,
}

fn default_citation_style() -> String {
    "gb7714".to_string()
}

fn default_word_count() -> u32 {
    5000
}

/// 项目响应
#[derive(Debug, Serialize)]
pub struct ProjectResponse {
    pub id: Uuid,
    pub title: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub discipline: Option<String>,
    pub citation_style: String,
    pub target_word_count: u32,
    pub current_word_count: u32,
    pub status: String,
}

// ── 知识库相关 DTO ──

/// 添加知识文档请求
#[derive(Debug, Deserialize)]
pub struct AddDocumentRequest {
    pub file_name: String,
    pub file_path: String,
    pub file_type: String,
    pub content: String,
    pub folder_id: Option<Uuid>,
}

/// 知识文档响应
#[derive(Debug, Serialize)]
pub struct DocumentResponse {
    pub id: Uuid,
    pub file_name: String,
    pub file_type: String,
    pub chunk_count: u32,
    pub indexed: bool,
    pub folder_id: Option<Uuid>,
}

// ── 知识库文件夹 DTO ──

#[derive(Debug, Deserialize)]
pub struct CreateFolderRequest {
    pub name: String,
    pub parent_id: Option<Uuid>,
}

#[derive(Debug, Deserialize)]
pub struct RenameFolderRequest {
    pub name: String,
}

#[derive(Debug, Deserialize)]
pub struct MoveDocumentRequest {
    pub folder_id: Option<Uuid>,
}

#[derive(Debug, Serialize)]
pub struct FolderResponse {
    pub id: Uuid,
    pub name: String,
    pub parent_id: Option<Uuid>,
    pub sort_order: i32,
    pub document_count: usize,
}

// ── 知识广场链接 DTO ──

#[derive(Debug, Deserialize)]
pub struct CreateProjectLinkRequest {
    pub resource_id: Uuid,
    pub resource_name: Option<String>,
    pub link_type: String,
}

#[derive(Debug, Serialize)]
pub struct ProjectLinkResponse {
    pub id: Uuid,
    pub resource_id: Uuid,
    pub resource_name: String,
    pub link_type: String,
    pub created_at: String,
}

// ── 写作相关 DTO ──

/// 自动驾驶启动请求（已废弃：project_id 改为路径参数）
#[derive(Debug, Deserialize)]
pub struct StartAutopilotRequest {
    pub project_id: Uuid,
}

/// 自动驾驶阶段进度响应
#[derive(Debug, Serialize)]
pub struct AutopilotProgressResponse {
    pub session_id: Uuid,
    pub status: String,
    pub current_phase: String,
    pub current_section: Option<String>,
    pub token_used: u64,
    pub error_count: u32,
    /// 已完成章节数
    #[serde(skip_serializing_if = "Option::is_none")]
    pub completed_sections: Option<usize>,
    /// 总章节数
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total_sections: Option<usize>,
    /// 进度百分比
    #[serde(skip_serializing_if = "Option::is_none")]
    pub progress_percent: Option<f32>,
}

/// 更新项目请求
#[derive(Debug, Deserialize)]
pub struct UpdateProjectRequest {
    pub title: Option<String>,
    #[serde(rename = "abstract_text")]
    pub abstract_text: Option<String>,
    pub keywords: Option<Vec<String>>,
    pub discipline: Option<String>,
    pub citation_style: Option<String>,
    pub target_word_count: Option<u32>,
}

// ── 统计概览 DTO ──

/// 统计概览响应
#[derive(Debug, Serialize)]
pub struct StatsOverviewResponse {
    pub total_projects: usize,
    pub active_projects: usize,
    pub completed_projects: usize,
    pub total_words: u64,
    pub knowledge_documents: usize,
    pub recent_projects: Vec<ProjectResponse>,
}

/// 更新大纲请求
#[derive(Debug, Deserialize)]
pub struct UpdateOutlineRequest {
    pub nodes: Vec<OutlineNodeUpdateItem>,
}

#[derive(Debug, Deserialize)]
pub struct OutlineNodeUpdateItem {
    pub id: Option<Uuid>,
    pub title: String,
    pub level: u8,
    pub parent_id: Option<Uuid>,
    pub sort_order: Option<i32>,
    pub status: Option<String>,
    pub content: Option<String>,
}

/// 大纲节点添加请求
#[derive(Debug, Deserialize)]
pub struct AddOutlineNodeRequest {
    pub title: String,
    pub parent_id: Option<Uuid>,
    pub level: Option<u8>,
}

/// 大纲节点重命名请求
#[derive(Debug, Deserialize)]
pub struct RenameOutlineNodeRequest {
    pub title: String,
}

/// 大纲节点响应
#[derive(Debug, Serialize)]
pub struct OutlineNodeResponse {
    pub id: Uuid,
    pub title: String,
    pub level: u8,
    pub parent_id: Option<Uuid>,
    pub status: String,
    pub content: Option<String>,
    pub argument_summary: Option<String>,
}

/// 熔断器状态响应
#[derive(Debug, Serialize)]
pub struct CircuitBreakerResponse {
    pub error_count: u32,
    pub threshold: u32,
    pub is_open: bool,
    pub is_running: bool,
}

/// 通用 API 响应
#[derive(Debug, Serialize)]
pub struct ApiResponse<T: Serialize> {
    pub success: bool,
    pub data: Option<T>,
    pub message: String,
}

impl<T: Serialize> ApiResponse<T> {
    pub fn ok(data: T) -> Self {
        Self {
            success: true,
            data: Some(data),
            message: "ok".to_string(),
        }
    }
}

// SSE 事件类型
#[derive(Debug, Serialize)]
pub struct AutopilotSseEvent {
    #[serde(rename = "type")]
    pub event_type: String,
    pub phase: Option<String>,
    pub section_title: Option<String>,
    pub content_delta: Option<String>,
    pub message: Option<String>,
    pub progress_pct: Option<f32>,
}

// ── 章节 & 引用 DTO ──

#[derive(Debug, Serialize, Deserialize)]
pub struct SectionDataResponse {
    pub id: Uuid,
    pub title: String,
    pub level: u8,
    pub content: Option<String>,
    pub status: String,
    pub citations: Vec<String>,
}

#[derive(Debug, Deserialize)]
pub struct SaveSectionRequest {
    pub content: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CitationItemResponse {
    pub id: Uuid,
    pub formatted_text: String,
    pub authors: String,
    pub year: Option<i32>,
    pub title: Option<String>,
    pub journal: Option<String>,
    pub doi: Option<String>,
    pub url: Option<String>,
}

// ── 文风模板 & 写作提示词 DTO ──

#[derive(Debug, Serialize)]
pub struct StyleTemplateResponse {
    pub id: Uuid,
    pub name: String,
    pub description: String,
}

#[derive(Debug, Serialize)]
pub struct PromptTemplateResponse {
    pub id: Uuid,
    pub name: String,
    pub description: String,
}

// ── LLM 相关 DTO ──

/// LLM 连接测试请求
#[derive(Debug, Deserialize)]
pub struct LLMTestRequest {
    pub api_key: String,
    pub base_url: String,
    pub model: String,
    pub prompt: String,
    #[serde(default = "default_true")]
    pub stream: bool,
}

fn default_true() -> bool {
    false
}

/// LLM 测试响应
#[derive(Debug, Serialize)]
pub struct LLMTestResponse {
    pub response: String,
    pub model: String,
    pub token_usage: Option<LLMTokenUsage>,
}

/// Token 用量
#[derive(Debug, Serialize)]
pub struct LLMTokenUsage {
    pub prompt_tokens: u32,
    pub completion_tokens: u32,
    pub total_tokens: u32,
}

/// LLM 配置档案（前端 ↔ 后端同步）
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct LLMProfileData {
    pub id: String,
    pub name: String,
    pub provider: String,
    pub api_key: String,
    pub base_url: String,
    pub model: String,
    pub temperature: f32,
    pub max_tokens: u32,
    pub is_active: bool,
}

/// LLM 配置请求（PUT）
#[derive(Debug, Serialize, Deserialize)]
pub struct LLMConfigRequest {
    pub profiles: Vec<LLMProfileData>,
    pub active_profile_id: String,
    pub default_model: String,
}

/// LLM 配置响应（GET）
#[derive(Debug, Serialize)]
pub struct LLMConfigData {
    pub config: LLMConfigPayload,
    pub runtime: LLMRuntimeInfo,
}

#[derive(Debug, Serialize)]
pub struct LLMConfigPayload {
    pub profiles: Vec<LLMProfileData>,
    pub active_profile_id: String,
    pub default_model: String,
}

#[derive(Debug, Serialize)]
pub struct LLMRuntimeInfo {
    pub provider: String,
    pub model: String,
    pub protocol: String,
    pub using_mock: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
}