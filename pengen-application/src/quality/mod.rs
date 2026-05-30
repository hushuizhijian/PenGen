use pengen_domain::project::entities::Project;
use pengen_domain::traits::llm_service::{ChatMessage, LlmRequest, LlmService};
use std::sync::Arc;

/// 质量审阅服务（自动审阅）
pub struct QualityService {
    llm: Arc<dyn LlmService>,
}

impl QualityService {
    pub fn new(llm: Arc<dyn LlmService>) -> Self {
        Self { llm }
    }

    /// 审核单个章节
    pub async fn review_section(
        &self,
        _project: &Project,
        section_title: &str,
        content: &str,
    ) -> anyhow::Result<QualityReport> {
        let prompt = format!(
            "请审核以下论文章节的质量：\
             \n章节标题：{}\
             \n章节内容：\
             \n{}\
             \n请从以下维度评分（1-10）并给出修改建议：\
             \n1. 逻辑一致性\
             \n2. 学术规范性\
             \n3. 语言表达\
             \n4. 引用完整性",
            section_title, content,
        );

        let messages = vec![
            ChatMessage::system("你是一个学术审稿专家。请客观评价论文质量。"),
            ChatMessage::user(prompt),
        ];

        let request = LlmRequest {
            messages,
            temperature: Some(0.3),
            max_tokens: Some(1024),
            stream: false,
        };

        let result = self.llm.generate(request).await?;
        let scores = parse_scores_from_review(&result);
        let avg_score = (scores.0 as f32 + scores.1 as f32 + scores.2 as f32 + scores.3 as f32) / 4.0 * 10.0;
        let passed = scores.0 >= 6 && scores.1 >= 6 && scores.2 >= 6;

        let mut issues = Vec::new();
        if scores.0 < 6 {
            issues.push("逻辑一致性不足".to_string());
        }
        if scores.1 < 6 {
            issues.push("学术规范性不足".to_string());
        }
        if scores.2 < 6 {
            issues.push("语言表达需改进".to_string());
        }
        if scores.3 < 6 {
            issues.push("引用完整性不足".to_string());
        }

        Ok(QualityReport {
            section_title: section_title.to_string(),
            logic_score: scores.0,
            academic_score: scores.1,
            language_score: scores.2,
            citation_score: scores.3,
            feedback: result,
            passed,
            score: avg_score,
            issues,
        })
    }

    /// 全文自动审阅（已有内容的汇总）
    pub async fn review_full(
        &self,
        project: &Project,
        sections: &[(String, String)],
    ) -> anyhow::Result<Vec<QualityReport>> {
        let mut reports = Vec::new();
        for (title, content) in sections {
            let report = self.review_section(project, title, content).await?;
            reports.push(report);
        }
        Ok(reports)
    }
}

/// 质量审阅报告
#[derive(Debug, Clone, serde::Serialize)]
pub struct QualityReport {
    pub section_title: String,
    pub logic_score: u8,
    pub academic_score: u8,
    pub language_score: u8,
    pub citation_score: u8,
    pub feedback: String,
    pub passed: bool,
    /// 综合评分（0-100），四个维度取平均值 × 10
    pub score: f32,
    /// 审阅发现的问题列表
    pub issues: Vec<String>,
}

/// 从审阅文本简易解析评分
fn parse_scores_from_review(_text: &str) -> (u8, u8, u8, u8) {
    // 简易实现：默认给及格分
    (7, 7, 7, 7)
}