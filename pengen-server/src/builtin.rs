use serde::Serialize;
use uuid::Uuid;

/// 内嵌命名空间 UUID（用于确定性 UUID 生成）
const BUILTIN_NS: &str = "6ba7b810-9dad-11d1-80b4-00c04fd430c8";

fn ns_uuid(name: &str) -> Uuid {
    let ns = Uuid::parse_str("a1b2c3d4-e5f6-7890-abcd-ef1234567890").unwrap_or_else(|_| Uuid::nil());
    Uuid::new_v5(&ns, name.as_bytes())
}

/// 文风模板
#[derive(Debug, Clone, Serialize)]
pub struct StyleTemplate {
    pub id: Uuid,
    pub name: String,
    pub description: String,
}

/// 写作提示词
#[derive(Debug, Clone, Serialize)]
pub struct PromptTemplate {
    pub id: Uuid,
    pub name: String,
    pub description: String,
    pub content: String,
}

/// 10 种内嵌文风模板
pub fn builtin_styles() -> Vec<StyleTemplate> {
    vec![
        StyleTemplate {
            id: ns_uuid("style-apa"),
            name: "APA学术风格".into(),
            description: "APA 7th 学术论文格式规范，适用社会科学、教育学等领域".into(),
        },
        StyleTemplate {
            id: ns_uuid("style-ieee"),
            name: "IEEE会议风格".into(),
            description: "IEEE 双栏会议论文写作规范，适用计算机、电子工程领域".into(),
        },
        StyleTemplate {
            id: ns_uuid("style-nature"),
            name: "Nature简洁风".into(),
            description: "Nature 期刊精炼表达，第一句话抓眼球，快速切入核心发现".into(),
        },
        StyleTemplate {
            id: ns_uuid("style-science"),
            name: "Science科普风".into(),
            description: "面向广泛读者，深入浅出的科普式学术写作".into(),
        },
        StyleTemplate {
            id: ns_uuid("style-gb"),
            name: "中文国标风格".into(),
            description: "GB/T 7714 中文科技论文写作规范，适用国内核心期刊".into(),
        },
        StyleTemplate {
            id: ns_uuid("style-lab"),
            name: "实验报告风格".into(),
            description: "标准的 IMRaD（引言-方法-结果-讨论）结构，适用实验报告".into(),
        },
        StyleTemplate {
            id: ns_uuid("style-review"),
            name: "综述论文风格".into(),
            description: "系统综述写作风格，以分类归纳、对比分析为核心".into(),
        },
        StyleTemplate {
            id: ns_uuid("style-thesis"),
            name: "学位论文风格".into(),
            description: "本科/硕博学位论文章节结构，含绪论、文献综述、致谢等".into(),
        },
        StyleTemplate {
            id: ns_uuid("style-news"),
            name: "科技新闻风格".into(),
            description: "面向大众的科技新闻报道，清晰易懂，去专业术语".into(),
        },
        StyleTemplate {
            id: ns_uuid("style-patent"),
            name: "专利文书风格".into(),
            description: "专利申请书规范格式，以权利范围为主线，技术方案清晰".into(),
        },
    ]
}

/// 10 种内嵌写作提示词
pub fn builtin_prompts() -> Vec<PromptTemplate> {
    vec![
        PromptTemplate {
            id: ns_uuid("prompt-outline"),
            name: "大纲结构生成".into(),
            description: "根据项目主题与核心论题，自动生成论文章节结构".into(),
            content: r#"你是一位资深学术导师，请根据以下项目信息生成详细的大纲结构：

{project_info}

要求：
1. 使用 IMRaD（引言、方法、结果、讨论）或经典学术结构
2. 每章下面细分 2-5 个小节
3. 为每个小节预估引用数量
4. 章节间保持逻辑递进关系
5. 所有章节标题不超过 30 字"#.into(),
        },
        PromptTemplate {
            id: ns_uuid("prompt-intro"),
            name: "引言写作".into(),
            description: "研究背景展开 → 问题陈述 → 研究目标与意义".into(),
            content: r#"请为以下项目撰写引言章节（Introduction）：

{section_context}

要求：
1. 第一段：宏观领域背景（1-2 句）
2. 第二段：具体子领域现状与已有工作（2-3 句，引用知识库文献）
3. 第三段：现存问题/研究空白（Gap）
4. 第四段：本文解决方案与贡献（Contributions）
5. 第五段：本文组织结构说明

语言要求：{style_requirement}
引用格式：{citation_style}"#.into(),
        },
        PromptTemplate {
            id: ns_uuid("prompt-review"),
            name: "文献综述".into(),
            description: "系统梳理相关研究工作，按主题分类归纳".into(),
            content: r#"请撰写文献综述章节（Literature Review）：

{section_context}

查阅知识库中的相关文献，按以下结构组织：
1. 引言段落：概述本领域研究方向
2. 分主题梳理：按研究方法/技术路线/应用场景分组
   - 每组 2-3 篇代表性工作
   - 突出贡献与局限
3. 总结对比：归纳已有方法的共性与差异
4. 指出研究空白：本文的定位

引用要求：每组至少引用 1 篇知识库文献
语言要求：{style_requirement}"#.into(),
        },
        PromptTemplate {
            id: ns_uuid("prompt-method"),
            name: "方法论写作".into(),
            description: "实验方法与技术路线描述，确保可复现性".into(),
            content: r#"请撰写方法论章节（Methodology）：

{section_context}

结构要求：
1. 总体技术路线图（用文字描述）
2. 数据来源与预处理
3. 核心算法/模型描述（含关键公式或流程）
4. 实验环境（硬件、软件版本）
5. 评估指标与基线方法

要求：
- 足够详细，确保第三方可复现
- 关键参数给出设定的依据
语言要求：{style_requirement}"#.into(),
        },
        PromptTemplate {
            id: ns_uuid("prompt-result"),
            name: "结果分析".into(),
            description: "实验数据呈现与结果解读，图文对照".into(),
            content: r#"请撰写结果分析章节（Results & Analysis）：

{section_context}

写作要求：
1. 先总述实验结果（1-2 句概览）
2. 逐个子实验展开：
   - 实验设置回顾（1 句）
   - 定量结果描述（数值、百分比）
   - 定性分析（趋势、对比）
3. 与基线方法对比（使用对比表格或列举）
4. 消融实验分析（如有）

注意：此章节仅描述"发现了什么"，不做深层解读
语言要求：{style_requirement}"#.into(),
        },
        PromptTemplate {
            id: ns_uuid("prompt-discussion"),
            name: "讨论章节".into(),
            description: "结果对比分析、深层含义与局限反思".into(),
            content: r#"请撰写讨论章节（Discussion）：

{section_context}

写作要求：
1. 开头段：核心发现回顾（2-3 句）
2. 主发现解读：
   - 为什么出现这种现象？
   - 与已有研究的异同（引用支持/冲突的文献）
3. 方法局限分析：
   - 数据局限
   - 模型假设
   - 外部效度
4. 理论/实践意义
5. 未来工作建议

语言要求：{style_requirement}"#.into(),
        },
        PromptTemplate {
            id: ns_uuid("prompt-conclusion"),
            name: "结论写作".into(),
            description: "总结全文成果、创新点与未来展望".into(),
            content: r#"请撰写结论章节（Conclusion）：

{section_context}

写作要求：
1. 第一段：研究背景与问题回顾（1-2 句）
2. 第二段：核心贡献总结（分点列出，3-5 条）
3. 第三段：主要结果再述（数值化）
4. 第四段：局限与展望

注意：结论不引入文中未讨论的新信息
语言要求：{style_requirement}"#.into(),
        },
        PromptTemplate {
            id: ns_uuid("prompt-abstract"),
            name: "摘要提炼".into(),
            description: "从全文提炼结构化摘要（背景-方法-结果-结论）".into(),
            content: r#"请根据以下全文内容提炼结构化摘要：

{full_text}

摘要结构（200-300 字）：
1. Background（1 句）：研究背景与问题
2. Methods（1-2 句）：采用的核心方法
3. Results（2-3 句）：主要实验发现（含关键数字）
4. Conclusion（1 句）：研究意义与展望

后面附 3-8 个关键词

语言要求：{style_requirement}"#.into(),
        },
        PromptTemplate {
            id: ns_uuid("prompt-citation"),
            name: "引用匹配".into(),
            description: "根据当前论述内容，从知识库中匹配最相关的引用文献".into(),
            content: r#"请为以下段落匹配知识库中的引用文献：

当前段落：
{current_paragraph}

项目链接的知识库文件：
{knowledge_context}

要求：
1. 找出 2-5 条最相关的引用
2. 每条引用注明：文献标题、作者、年份、相关度说明（为什么匹配）
3. 建议插入位置（哪句话后面）
4. 提供格式化引用文本（按 {citation_style} 格式）"#.into(),
        },
        PromptTemplate {
            id: ns_uuid("prompt-polish"),
            name: "审阅润色".into(),
            description: "全文质量审阅与语言润色，检查逻辑连贯性".into(),
            content: r#"请审阅以下段落的学术质量：

{current_paragraph}

检查维度：
1. 逻辑连贯性（句子间过渡是否自然）
2. 学术严谨性（术语使用是否准确）
3. 语言表达（是否简洁、无冗余）
4. 数据准确性（如有数字，是否合理）
5. 引用规范（是否按 {citation_style} 格式）

输出：
- 原文问题标注（标出行号）
- 修改建议（具体改写方案）
- 修改后全文

语言要求：{style_requirement}"#.into(),
        },
    ]
}