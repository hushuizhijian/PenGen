use pengen_domain::project::entities::OutlineNode;
use pengen_domain::project::value_objects::{CitationStyle, OutlineNodeStatus};
use pengen_domain::traits::llm_service::{ChatMessage, LlmRequest, LlmService};
use pengen_domain::traits::repository::ProjectRepository;
use std::sync::Arc;
use uuid::Uuid;

/// 大纲服务 — 自动生成论文大纲
pub struct OutlineService {
    project_repo: Arc<dyn ProjectRepository>,
    llm: Arc<dyn LlmService>,
}

impl OutlineService {
    pub fn new(
        project_repo: Arc<dyn ProjectRepository>,
        llm: Arc<dyn LlmService>,
    ) -> Self {
        Self { project_repo, llm }
    }

    /// 自动生成大纲（基于标题和学科）
    pub async fn generate_outline(
        &self,
        project_id: &Uuid,
        title: &str,
        discipline: Option<&str>,
        _citation_style: &CitationStyle,
    ) -> anyhow::Result<Vec<OutlineNode>> {
        let prompt = format!(
            "你是一个学术写作助手。请为以下论文题目生成一个完整的论文大纲。\
             \n论文标题：{}\
             \n学科领域：{}\
             \n要求：生成 3-5 个一级章节，每个一级章节下 2-3 个二级小节。\
             \n输出格式：每行一个标题，缩进用两个空格表示层级。",
            title,
            discipline.unwrap_or("通用")
        );

        let messages = vec![
            ChatMessage::system("你是一个学术写作大纲生成专家。"),
            ChatMessage::user(prompt),
        ];

        let request = LlmRequest {
            messages,
            temperature: Some(0.5),
            max_tokens: Some(2048),
            stream: false,
        };

        let result = self.llm.generate(request).await?;
        let nodes = parse_outline_from_text(&result, *project_id);

        // 持久化大纲节点
        for node in &nodes {
            self.project_repo.create_outline_node(node).await?;
        }

        tracing::info!("大纲生成完成，共 {} 个节点", nodes.len());
        Ok(nodes)
    }

    /// 获取项目大纲树
    pub async fn get_outline(
        &self,
        project_id: &Uuid,
    ) -> anyhow::Result<Vec<OutlineNode>> {
        self.project_repo.find_outline_nodes(project_id).await
    }

    /// 整体替换大纲（先删后建）
    pub async fn replace_outline(
        &self,
        project_id: &Uuid,
        new_nodes: &[OutlineNode],
    ) -> anyhow::Result<Vec<OutlineNode>> {
        let existing = self.project_repo.find_outline_nodes(project_id).await?;
        for node in &existing {
            self.project_repo.delete_outline_node(&node.id).await?;
        }
        for node in new_nodes {
            self.project_repo.create_outline_node(node).await?;
        }
        tracing::info!("大纲已整体替换: {} 个节点", new_nodes.len());
        Ok(new_nodes.to_vec())
    }

    /// 添加大纲节点
    pub async fn add_node(
        &self,
        project_id: &Uuid,
        title: &str,
        parent_id: Option<&Uuid>,
        level: Option<u8>,
    ) -> anyhow::Result<OutlineNode> {
        let siblings = self.project_repo.find_outline_nodes(project_id).await?;
        let auto_level = level.unwrap_or(if parent_id.is_some() { 2u8 } else { 1u8 });
        let max_sort = siblings.iter().map(|n| n.sort_order).max().unwrap_or(-1);

        let node = OutlineNode {
            id: Uuid::new_v4(),
            project_id: *project_id,
            parent_id: parent_id.copied(),
            title: title.to_string(),
            level: auto_level,
            argument_summary: None,
            estimated_citations: 0,
            sort_order: max_sort + 1,
            status: OutlineNodeStatus::Pending,
            content: None,
            created_at: chrono::Utc::now(),
            updated_at: chrono::Utc::now(),
        };

        self.project_repo.create_outline_node(&node).await?;
        tracing::info!("大纲节点已添加: {} -> {}", node.id, node.title);
        Ok(node)
    }

    /// 删除大纲节点（递归删除子节点）
    pub async fn delete_node(
        &self,
        project_id: &Uuid,
        node_id: &Uuid,
    ) -> anyhow::Result<()> {
        tracing::info!(
            "🔥 Application delete_node 入口: project={}, node={}",
            project_id,
            node_id
        );

        let nodes = self.project_repo.find_outline_nodes(project_id).await?;
        let mut to_delete = vec![*node_id];

        let mut children: Vec<Uuid> = nodes
            .iter()
            .filter(|n| n.parent_id.as_ref() == Some(node_id))
            .map(|n| n.id)
            .collect();
        to_delete.append(&mut children);

        for id in &to_delete {
            self.project_repo.delete_outline_node(id).await?;
        }

        tracing::info!("大纲节点及子节点已删除: {} 个", to_delete.len());
        Ok(())
    }

    /// 重命名大纲节点
    pub async fn rename_node(
        &self,
        _project_id: &Uuid,
        node_id: &Uuid,
        new_title: &str,
    ) -> anyhow::Result<OutlineNode> {
        let nodes = self
            .project_repo
            .find_outline_nodes(_project_id)
            .await?;
        let node = nodes
            .iter()
            .find(|n| &n.id == node_id)
            .ok_or_else(|| anyhow::anyhow!("大纲节点不存在"))?;

        let mut updated = node.clone();
        updated.title = new_title.to_string();
        updated.updated_at = chrono::Utc::now();

        self.project_repo.update_outline_node(&updated).await?;
        tracing::info!("大纲节点已重命名: {} -> {}", node.title, new_title);
        Ok(updated)
    }
}

/// 从 LLM 生成的文本解析大纲节点
fn parse_outline_from_text(text: &str, project_id: Uuid) -> Vec<OutlineNode> {
    let mut nodes = Vec::new();
    let mut last_parent_id: Option<Uuid> = None;

    for (idx, line) in text.lines().enumerate() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }

        // 去除列表符号
        let title = trimmed
            .trim_start_matches(|c: char| c.is_ascii_digit() || c == '.' || c == ' ' || c == '-')
            .trim()
            .to_string();

        if title.is_empty() {
            continue;
        }

        // 算缩进层级
        let indent = line.chars().take_while(|c| c.is_whitespace()).count();
        let level = if indent == 0 { 1u8 } else { 2u8 };

        let node_id = Uuid::new_v4();
        let parent_id = if level == 1 { None } else { last_parent_id };

        let node = OutlineNode {
            id: node_id,
            project_id,
            parent_id,
            title,
            level,
            argument_summary: None,
            estimated_citations: 0,
            sort_order: idx as i32,
            status: OutlineNodeStatus::Pending,
            content: None,
            created_at: chrono::Utc::now(),
            updated_at: chrono::Utc::now(),
        };

        if level == 1 {
            last_parent_id = Some(node_id);
        }

        nodes.push(node);
    }

    nodes
}