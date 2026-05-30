use pengen_domain::knowledge::entities::KnowledgeChunk;
use pengen_domain::project::entities::{OutlineNode, Project};
use pengen_domain::project::value_objects::OutlineNodeStatus;
use pengen_domain::traits::llm_service::{ChatMessage, LlmRequest, LlmService, LlmStreamChunk};
use pengen_domain::traits::repository::ProjectRepository;
use std::sync::Arc;
use tokio_stream::{Stream, StreamExt};
use uuid::Uuid;

/// 写作服务 — 按大纲节点逐节生成正文
pub struct WritingService {
    project_repo: Arc<dyn ProjectRepository>,
    llm: Arc<dyn LlmService>,
}

impl WritingService {
    pub fn new(
        project_repo: Arc<dyn ProjectRepository>,
        llm: Arc<dyn LlmService>,
    ) -> Self {
        Self { project_repo, llm }
    }

    /// 流式生成单个章节内容（带 RAG 上下文注入）
    pub async fn generate_section_stream(
        &self,
        node: &OutlineNode,
        project: &Project,
        rag_chunks: &[KnowledgeChunk],
    ) -> anyhow::Result<
        Box<dyn Stream<Item = anyhow::Result<LlmStreamChunk>> + Send + Unpin>,
    > {
        let rag_context = if rag_chunks.is_empty() {
            String::new()
        } else {
            let texts: Vec<String> = rag_chunks
                .iter()
                .map(|c| format!("[来源: {}] {}", c.page_ref.as_deref().unwrap_or("未知"), c.content))
                .collect();
            format!("\n\n参考知识库内容:\n{}", texts.join("\n\n"))
        };

        let prompt = format!(
            "你是一个学术写作专家。请撰写以下章节的正文内容。\
             \n论文标题：{}\
             \n当前章节：{} ({}级标题)\
             \n目标字数：约 {} 字\
             {}\
             \n要求：使用学术语言，保持逻辑严密，如有引用请在文末标注。",
            project.title,
            node.title,
            node.level,
            project.target_word_count / project.target_word_count.max(1).min(3) as u32,
            rag_context,
        );

        let messages = vec![
            ChatMessage::system("你是一个严谨的学术写作助手。生成的内容应使用 Markdown 格式，保持段落结构清晰。"),
            ChatMessage::user(prompt),
        ];

        let request = LlmRequest {
            messages,
            temperature: Some(0.6),
            max_tokens: Some(
                (project.target_word_count as f32 * 1.5) as u32,
            ),
            stream: true,
        };

        self.llm.stream_generate(request).await
    }

    /// 保存章节内容
    pub async fn save_section_content(
        &self,
        project_id: &Uuid,
        node_id: &Uuid,
        content: String,
    ) -> anyhow::Result<()> {
        let nodes = self.project_repo.find_outline_nodes(project_id).await?;
        if let Some(mut node) = nodes.into_iter().find(|n| n.id == *node_id) {
            node.content = Some(content);
            node.status = OutlineNodeStatus::Done;
            self.project_repo.update_outline_node(&node).await?;
        }
        Ok(())
    }

    /// 获取单个章节（大纲节点）
    pub async fn get_section(
        &self,
        project_id: &Uuid,
        node_id: &Uuid,
    ) -> anyhow::Result<Option<OutlineNode>> {
        let nodes = self.project_repo.find_outline_nodes(project_id).await?;
        Ok(nodes.into_iter().find(|n| n.id == *node_id))
    }

    /// 为指定章节触发 LLM 生成并保存
    pub async fn write_section(
        &self,
        project_id: &Uuid,
        node_id: &Uuid,
    ) -> anyhow::Result<OutlineNode> {
        let project = self
            .project_repo
            .find_by_id(project_id)
            .await?
            .ok_or_else(|| anyhow::anyhow!("项目不存在"))?;
        let nodes = self.project_repo.find_outline_nodes(project_id).await?;
        let node = nodes
            .into_iter()
            .find(|n| n.id == *node_id)
            .ok_or_else(|| anyhow::anyhow!("章节不存在"))?;

        let mut stream = self
            .generate_section_stream(&node, &project, &[])
            .await?;
        let mut content = String::new();
        while let Some(chunk) = stream.next().await {
            content.push_str(&chunk?.content);
        }

        self.save_section_content(project_id, node_id, content.clone())
            .await?;

        let updated_nodes = self.project_repo.find_outline_nodes(project_id).await?;
        updated_nodes
            .into_iter()
            .find(|n| n.id == *node_id)
            .ok_or_else(|| anyhow::anyhow!("章节写入后未找到"))
    }
}