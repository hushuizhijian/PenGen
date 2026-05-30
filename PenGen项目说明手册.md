# PenGen（笔枢）项目说明手册

> **版本**：1.5.0 | **许可证**：Apache 2.0 + Commons Clause | **最后更新**：2026-05-30

---

## 一、项目概述

### 1.1 什么是 PenGen

PenGen（笔枢）是一个**开源学术写作引擎内核（Academic Writing Engine Kernel）**，定位为 AI Agent 数字员工，专门处理论文、课题报告、教材等长篇学术文档的自动化写作。

大多数 AI 写作工具解决的是"生成一段文字"的问题。PenGen 解决的是一个更难的工程问题：

> **如何让 AI 系统在数万字的学术文档跨度里，维持论证一致性、引用完整性、逻辑链闭环，并在无人值守的条件下持续自动推进？**

这是一个**系统工程问题**。PenGen 的答案是：构建一套完整的学术写作状态管理基础设施，让 LLM 只做它最擅长的事 — 在结构化上下文中生成高质量学术段落，并自动匹配知识库引用。

### 1.2 核心能力

- **本地知识库 RAG**：上传 PDF / Word / md文本 / txt文本，自动解析、分块、向量索引，生成时实时检索注入
- **自动引用匹配**：正文生成后自动从知识库匹配引用来源，支持 GB/T 7714 / APA / MLA 格式化输出
- **自动驾驶守护进程**：输入标题即可全自动完成大纲生成 → 逐节写作 → 引用匹配 → 质量校验，全程无人值守
- **半成品续写**：接收写到一半的论文，自动分析已有结构后无缝接续
- **知识广场（Knowledge Plaza）**：统一资源枢纽，支持知识库文件夹分类管理、项目级文件夹链接、文风绑定、提示词模板；替代传统的单维度质量监控面板

### 1.3 技术栈一览

| 层       | 技术                         | 说明                                                           |
| -------- | ---------------------------- | -------------------------------------------------------------- |
| 后端框架 | Rust + Axum + Tokio          | 原生异步、零成本抽象、内存安全                                 |
| 架构范式 | Cargo Workspace 三层架构     | pengen-domain / pengen-application / pengen-infrastructure     |
| AI 接入  | OpenAI 兼容协议              | 统一接口抽象，支持 OpenAI / Anthropic Claude / 火山方舟 Doubao |
| 向量存储 | LanceDB                      | Rust 原生嵌入式，列式存储，零外部依赖                          |
| 主数据库 | SQLite（sqlx）               | 嵌入式零依赖，编译时 SQL 校验                                  |
| 文档解析 | lopdf + quick-xml + scraper  | PDF / Word / HTML 多格式文本提取                               |
| 前端     | React 18 + TypeScript + Vite | 组件类型安全                                                   |
| UI 库    | Ant Design 5 + ECharts       | 企业级组件库，大纲树与质量监控可视化                           |
| 状态管理 | Zustand                      | 轻量、简洁                                                     |

---

## 二、内核架构（五大子系统）

### 2.1 学术写作状态机（Academic State Machine）

引擎在任意时刻都持有完整的写作快照，包含：

- **论文设定库（Thesis Bible）**：标题、摘要、关键词、学科领域、引用格式（GB/T 7714 / APA / MLA）、目标字数
- **大纲树（Outline Tree）**：层级化章节结构，每个节点绑定论点摘要 + 预计引用数量
- **论点图谱（Argument Graph）**：`主张 → 论据 → 来源` 三元链，追踪论证完整性
- **引用注册表（Citation Registry）**：所有已引用文献的元数据（作者、年份、标题、期刊、DOI、来源文件路径）
- **章节摘要链（Section Summary Chain）**：每节生成后自动压缩的摘要，构成跨节上下文骨架

任何一次段落生成，引擎都会从上述快照中动态装配上下文窗口，而非依赖模型自身的"记忆"。

### 2.2 知识检索增强层（Knowledge RAG Layer）

引擎维护基于 LanceDB 的本地向量索引，完整覆盖知识库文档：

- **文档解析管道**：PDF（lopdf）→ Word（quick-xml 解析 OOXML）→ HTML（scraper）→ 纯文本，自动提取作者、年份等元数据
- **语义分块**：保留段落边界，最小 256 / 最大 1024 token，滑动窗口重叠
- **混合检索**：向量相似度 + BM25 关键词，LanceDB 原生支持
- **溯源追踪**：每个 chunk 标记来源文件路径 + 页码/段落号，生成时自动注入引用标记

生成时，引擎通过当前节的关键词语义自动召回相关知识库片段，注入上下文，实现 RAG 增强写作。

### 2.3 学术自动驾驶守护进程（Academic Autopilot Daemon）

这是引擎最核心的系统组件。守护进程以阶段状态机的方式推进整篇论文的生成：

```
输入：标题（必填）+ 半成品论文（选填）
    │
    ├─▶ 阶段一：大纲生成
    │       根据标题 + 知识库相关文献 → LLM 生成论文大纲树
    │       每节点携带：论点摘要 + 预计引用来源
    │
    ├─▶ 阶段二：逐节生成循环
    │       ├─▶ RAG 检索（当前节关键词 → 相关文献片段）
    │       ├─▶ 上下文装配（大纲祖先节点 + 前一节摘要 + 引用注册表）
    │       ├─▶ LLM 流式段落生成
    │       ├─▶ 引用自动匹配（正文 [引用点] → 知识库来源 → 格式化）
    │       ├─▶ 论点一致性校验（自动审阅）
    │       └─▶ [自动审阅节点] → 通过则继续 / 不通过则重写
    │
    └─▶ 阶段三：输出
            完整论文正文 + 参考文献列表（按选定格式）
```

**关键工程特性**：

- **自动审阅**：每节生成后自动校验论点完整性和引用覆盖率，不通过自动重写，真正实现无人值守
- **半成品接续**：上传半成品论文后，引擎自动解析已有结构、提取已有论点、识别已有引用，从断点无缝续写
- **熔断保护**：连续失败超过阈值自动暂停，附带诊断信息
- **SSE 实时推流**：生成进度、Token 消耗、当前阶段、自动审阅结果全部通过 Server-Sent Events 实时推送
- **检查点快照**：阶段推进前自动存档，支持从任意检查点恢复

### 2.4 提示词策略层（Prompt Strategy Layer）

引擎暴露独立提示接点，每个接点均可通过配置文件独立覆写：

| 接点                 | 触发时机           | 可覆写项                               |
| -------------------- | ------------------ | -------------------------------------- |
| `outline-generate` | 大纲生成           | 系统提示、学科声线、节数约束           |
| `section-write`    | 每节正文生成       | 声线锚点、字数层级、引用密度要求       |
| `citation-match`   | 生成后引用匹配     | 匹配精度、格式模板                     |
| `argument-check`   | 论点一致性自动审阅 | 逻辑链完整性标准（主张→论据→来源）   |
| `style-polish`     | 文风打磨           | 学术规范约束（术语统一、被动语态偏好） |

每个提示包支持独立配置：系统提示、声线锚点、字数层级、引用密度、模型参数（temperature / top_p / max_tokens）。

### 2.5 学术质量监控（Academic Quality Monitor）

引擎内置学术写作质量的量化监控：

- **论证连贯性检查**：基于论点图谱，验证每个主张是否有对应的论据支撑、论据是否有来源引用
- **引用完整性检查**：引用注册表与正文交叉比对，确保正文中标记的引用全部出现在参考文献列表中
- **学术风格一致性**：基于向量余弦相似度计算当前段落与学科基准的偏离程度，偏离超过阈值触发风格修正
- **结构合规检查**：实际产出章节与大纲树逐一对比，检测遗漏或未覆盖的节
- **陈词滥调扫描**：规则库 + 语义相似度双重检测，标记"随着...的发展""众所周知"等高频模板表达

---

## 三、架构设计详解

### 3.1 架构总览

```
PenGen/
├── pengen-domain/            # 领域层 — 核心实体与 Trait 接口，零外部依赖
├── pengen-application/      # 应用层 — 用例编排
├── pengen-infrastructure/   # 基础设施层 — 技术实现（LLM 客户端、DB、向量存储）
├── pengen-server/           # 接口层 — Axum HTTP 服务（路由、SSE、中间件）
└── frontend/                # 前端 — React + TypeScript + Vite
```

Cargo Workspace 实现编译隔离，修改基础设施层不会重新编译领域层。

### 3.2 pengen-domain/ — 领域层

核心业务实体和仓储/服务 Trait 接口，不依赖任何外部框架。

| 子模块         | 路径                             | 职责                                                                             |
| -------------- | -------------------------------- | -------------------------------------------------------------------------------- |
| `project/`   | `pengen-domain/src/project/`   | 论文项目实体（Project）、大纲节点（OutlineNode）、论点声明（ArgumentClaim）      |
| `knowledge/` | `pengen-domain/src/knowledge/` | 知识文档（KnowledgeDoc）、知识分块（KnowledgeChunk）                             |
| `citation/`  | `pengen-domain/src/citation/`  | 引用条目（CitationEntry）、引用格式枚举（CitationStyle）                         |
| `autopilot/` | `pengen-domain/src/autopilot/` | 自动驾驶会话（AutopilotSession）、阶段枚举（Phase）、检查点（Checkpoint）        |
| `traits/`    | `pengen-domain/src/traits/`    | 仓储接口（ProjectRepo、KnowledgeRepo、CitationRepo）、LLM 服务接口（LlmService） |

### 3.3 pengen-application/ — 应用层

用例编排层，协调 domain 层与 infrastructure 层完成业务用例。

| 子模块         | 路径                                  | 职责                               |
| -------------- | ------------------------------------- | ---------------------------------- |
| `project/`   | `pengen-application/src/project/`   | 论文项目 CRUD、大纲管理            |
| `knowledge/` | `pengen-application/src/knowledge/` | 知识文档上传、解析、分块、索引编排 |
| `outline/`   | `pengen-application/src/outline/`   | LLM 大纲自动生成                   |
| `writing/`   | `pengen-application/src/writing/`   | 上下文装配 + LLM 流式段落生成      |
| `citation/`  | `pengen-application/src/citation/`  | 引用自动匹配与格式化               |
| `autopilot/` | `pengen-application/src/autopilot/` | 守护进程阶段状态机编排             |
| `quality/`   | `pengen-application/src/quality/`   | 论证检查、引用检查、风格检查       |

### 3.4 pengen-infrastructure/ — 基础设施层

技术实现层，可替换的实现细节。

| 子模块                  | 路径                                              | 职责                                                            |
| ----------------------- | ------------------------------------------------- | --------------------------------------------------------------- |
| `persistence/`        | `pengen-infrastructure/src/persistence/`        | SQLite 仓储实现（sqlx），含数据库迁移脚本                       |
| `vector/`             | `pengen-infrastructure/src/vector/`             | LanceDB 向量存储实现                                            |
| `llm/`                | `pengen-infrastructure/src/llm/`                | LLM 客户端：OpenAI / Anthropic / 火山方舟，统一 OpenAI 兼容协议 |
| `parser/`             | `pengen-infrastructure/src/parser/`             | 文档解析器：PDF / Word / HTML / 纯文本                          |
| `chunker/`            | `pengen-infrastructure/src/chunker/`            | 语义分块器                                                      |
| `citation_formatter/` | `pengen-infrastructure/src/citation_formatter/` | 引用格式化器：GB/T 7714 / APA 7th / MLA 9th                     |

### 3.5 pengen-server/ — 接口层

Axum HTTP 服务，承载所有对外 API。

| 子模块          | 路径                              | 职责                                                   |
| --------------- | --------------------------------- | ------------------------------------------------------ |
| `routes/`     | `pengen-server/src/routes/`     | 项目路由、知识库路由、自动驾驶路由、引用路由、质量路由 |
| `sse/`        | `pengen-server/src/sse/`        | SSE 实时进度推流                                       |
| `middleware/` | `pengen-server/src/middleware/` | CORS、日志、错误处理中间件                             |
| `di.rs`       | `pengen-server/src/di.rs`       | 依赖注入容器，装配所有服务实例                         |

---

## 四、数据模型

### 4.1 核心表（SQLite）

**项目级**

| 表名                | 关键字段                                                                                                             | 说明             |
| ------------------- | -------------------------------------------------------------------------------------------------------------------- | ---------------- |
| `projects`        | id, title, abstract, keywords, discipline, citation_style, target_word_count, current_word_count, status, created_at | 论文项目主表     |
| `outline_nodes`   | id, project_id, parent_id, title, level, argument_summary, estimated_citations, sort_order, status, content          | 大纲树（邻接表） |
| `argument_claims` | id, project_id, section_id, claim, evidence, source_ref, verified                                                    | 论点图谱三元组   |

**知识库级**

| 表名                    | 关键字段                                                                               | 说明           |
| ----------------------- | -------------------------------------------------------------------------------------- | -------------- |
| `knowledge_folders`   | id, name, parent_id, sort_order, created_at, updated_at                                | 知识库文件夹树 |
| `knowledge_documents` | id, file_name, file_path, file_type, chunk_count, indexed_at, metadata_json, folder_id | 知识文档注册表 |
| `knowledge_chunks`    | id, document_id, chunk_index, content, token_count, page_ref, lance_id                 | 文档分块表     |

**项目-知识链接（知识广场）**

| 表名                        | 关键字段                                                                                  | 说明                                                 |
| --------------------------- | ----------------------------------------------------------------------------------------- | ---------------------------------------------------- |
| `project_knowledge_links` | id, project_id, resource_id, resource_name, link_type(knowledge/style/prompt), created_at | 项目知识广场资源链接表（无外键约束，支持跨类型链接） |

**文风模板 & 写作提示词（内嵌内置）**

| 表名       | 说明                                                                                   |
| ---------- | -------------------------------------------------------------------------------------- |
| 文风模板   | 10 种内置文风模板（UUID ns v5 命名空间），无数据库表，由后端 `builtin.rs` 动态生成   |
| 写作提示词 | 10 种内置写作提示词（UUID ns v5 命名空间），无数据库表，由后端 `builtin.rs` 动态生成 |

### 知识广场三级资源模型

```
知识广场 ──▶ 知识库文件夹（knowledge）—— 用户创建，SQLite 持久化
         ├─▶ 文风模板（style）          —— 系统内置，builtin.rs 动态生成
         └─▶ 写作提示词（prompt）        —— 系统内置，builtin.rs 动态生成

project_knowledge_links 统一存储（resource_id + resource_name + link_type）
无 FK 约束：resource_id 可以是文件夹 UUID / 文风模板 UUID / 提示词 UUID
```

### 知识广场创作链路

```
作品加载 ──▶ 读取 project_knowledge_links
         ├─▶ 知识库文件（link_type = "knowledge"）→ RAG 检索 → 注入写作上下文
         ├─▶ 文风模板（link_type = "style"）      → 风格锚点 → 约束 LLM 输出格式
         └─▶ 写作提示词（link_type = "prompt"）    → 提示注入 → 引导 LLM 生成方向

三者并行链接到同一作品，LLM 生成时综合三类信息进行创作
```

### 10 种内嵌文风模板

| #  | 名称          | UUID 标识符       | 适用场景                                |
| -- | ------------- | ----------------- | --------------------------------------- |
| 1  | APA学术风格   | `style-apa`     | APA 7th 学术论文，社会科学、教育学      |
| 2  | IEEE会议风格  | `style-ieee`    | IEEE 双栏会议论文，计算机、电子工程     |
| 3  | Nature简洁风  | `style-nature`  | Nature 期刊精炼表达，快速切入核心发现   |
| 4  | Science科普风 | `style-science` | 面向广泛读者的科普式学术写作            |
| 5  | 中文国标风格  | `style-gb`      | GB/T 7714 中文科技论文，国内核心期刊    |
| 6  | 实验报告风格  | `style-lab`     | 标准 IMRaD 结构（引言/方法/结果/讨论）  |
| 7  | 综述论文风格  | `style-review`  | 系统综述，分类归纳、对比分析为核心      |
| 8  | 学位论文风格  | `style-thesis`  | 本科/硕博学位论文，含绪论/文献综述/致谢 |
| 9  | 科技新闻风格  | `style-news`    | 面向大众的科技报道，去专业术语          |
| 10 | 专利文书风格  | `style-patent`  | 专利申请书规范，以权利范围为主线        |

### 10 种内嵌写作提示词

| #  | 名称         | UUID 标识符           | 提示词用途                                      |
| -- | ------------ | --------------------- | ----------------------------------------------- |
| 1  | 大纲结构生成 | `prompt-outline`    | 根据项目主题与核心论题，自动生成 IMRaD 章节结构 |
| 2  | 引言写作     | `prompt-intro`      | 研究背景展开 → 问题陈述 → 研究目标与意义      |
| 3  | 文献综述     | `prompt-review`     | 系统梳理相关工作，按主题分类归纳                |
| 4  | 方法论写作   | `prompt-method`     | 实验方法与技术路线描述，确保可复现性            |
| 5  | 结果分析     | `prompt-result`     | 实验数据呈现与结果解读，图文对照                |
| 6  | 讨论章节     | `prompt-discussion` | 结果对比分析、深层含义与局限反思                |
| 7  | 结论写作     | `prompt-conclusion` | 总结全文成果、创新点与未来展望                  |
| 8  | 摘要提炼     | `prompt-abstract`   | 从全文提炼结构化摘要（背景-方法-结果-结论）     |
| 9  | 引用匹配     | `prompt-citation`   | 根据当前论述内容，从知识库匹配最相关引用        |
| 10 | 审阅润色     | `prompt-polish`     | 全文质量审阅与语言润色，检查逻辑连贯性          |

**提示词占位符说明**：

每个提示词支持以下变量注入：

| 占位符                  | 说明                                             |
| ----------------------- | ------------------------------------------------ |
| `{project_info}`      | 项目基本信息（标题/摘要/关键词/学科/目标字数）   |
| `{section_context}`   | 当前节上下文（大纲路径 + 相邻节摘要 + 论点图谱） |
| `{style_requirement}` | 链接的文风模板要求                               |
| `{citation_style}`    | 当前引用格式（GB/T 7714 / APA / MLA）            |
| `{knowledge_context}` | 项目链接的知识库文件内容                         |
| `{current_paragraph}` | 当前需要处理的目标段落                           |
| `{full_text}`         | 全文内容（用于摘要提炼等场景）                   |

### 前端交互设计（卡片式多选矩形块状布局）

```
┌─ 知识广场弹窗 ───────────────────────────────────────┐
│ ┌────────────┬────────────┬────────────┐              │
│ │ 📁 知识库  │ 🎨 文风模板 │ 💡 提示词  │ （Tab 切换） │
│ └────────────┴────────────┴────────────┘              │
│                                                       │
│ 当前项目已链接：                                       │
│ [知识库] 计算机视觉文献  ✕  [文风] IEEE ✕  [提示词] 引言 ✕ │
│ ─────────────────────────────────────────────────── │
│ 可用文风模板：                                         │
│                                                       │
│ ┌────────┐ ┌────────┐ ┌────────┐ ┌────────┐         │
│ │ ☑ APA  │ │ ☑ IEEE │ │ Nature │ │Science │         │
│ │ 学术   │ │ 会议   │ │ 简洁风 │ │ 科普风 │         │
│ └────────┘ └────────┘ └────────┘ └────────┘         │
│ ...                                                   │
│                                                       │
│ [全选未链接] [取消勾选]           [确认链接 (2)]      │
└───────────────────────────────────────────────────────┘
```

**交互规则**：

- 知识库文件夹：列表式布局（可展开查看文件）+ 勾选
- 文风模板：矩形卡片网格（`grid-template-columns: repeat(auto-fill, minmax(200px, 1fr))`）+ Checkbox + 点击整卡勾选
- 写作提示词：矩形卡片网格 + Checkbox + 点击整卡勾选
- 已链接的卡片：半透明（opacity: 0.75）+ 绿色「已链接」标签 + 禁止勾选 + 可取消链接
- 多选支持：跨 Tab 勾选状态保留（切换 Tab 不清除勾选）
- 「确认链接」按钮：批量创建链接，跳过已链接项
- 「全选未链接」：一键勾选当前 Tab 中所有未链接资源

**引用级**

| 表名                  | 关键字段                                                                                        | 说明       |
| --------------------- | ----------------------------------------------------------------------------------------------- | ---------- |
| `citation_registry` | id, document_id, chunk_id, formatted_text, authors, year, title, journal, doi, url, usage_count | 引用注册表 |

**运行时**

| 表名                   | 关键字段                                                                                                          | 说明         |
| ---------------------- | ----------------------------------------------------------------------------------------------------------------- | ------------ |
| `autopilot_sessions` | id, project_id, status, current_phase, current_section_id, token_used, error_count, checkpoint_data               | 自动驾驶会话 |
| `generation_logs`    | id, session_id, section_id, prompt_hash, model_name, tokens_in, tokens_out, latency_ms, quality_score, created_at | 生成日志     |

### 4.2 迁移追踪

| 表名            | 关键字段              | 说明                                     |
| --------------- | --------------------- | ---------------------------------------- |
| `_migrations` | name (PK), applied_at | 数据库迁移版本追踪表，每个迁移只执行一次 |

**迁移追踪机制（v1.5.0+）**：

```
服务器启动 ──▶ CREATE TABLE IF NOT EXISTS _migrations
          ├─▶ 读取已应用的迁移名 → HashSet
          ├─▶ 遍历迁移文件列表
          │   ├─▶ 已在 _migrations 中 → 跳过
          │   ├─▶ 003 特殊检查：pragmatic_table_info 检测 resource_id 列 → 已有则跳过
          │   └─▶ 未应用 → 执行 SQL → INSERT INTO _migrations
          └─▶ 日志输出：已应用数 / 新执行数 / 总数
```

**关键设计原则**：

- **每个迁移只执行一次**：通过 `_migrations` 表追踪，杜绝重复执行导致的数据丢失
- **幂等安全网**：003 迁移额外检查 `resource_id` 列是否存在，防止追加重启时误删数据
- **.ok() 宽容策略**：迁移语句内使用 `.ok()` 容忍 `ALTER TABLE ADD COLUMN` 列已存在等幂等操作

### 4.3 向量存储

- **存储**：LanceDB 嵌入式数据库，数据目录位于 `data/lancedb/`
- **索引**：每个 `knowledge_chunks` 记录通过 `lance_id` 关联 LanceDB 中的向量
- **检索**：混合检索模式 — 向量余弦相似度 + BM25 关键词匹配

### 4.4 应用日志

- **路径**：`logs/pengen.log`
- **框架**：Rust `tracing` 生态（`tracing-subscriber`）

---

## 五、API 设计（v1.2.2 — 已全部实现）

### 5.1 统计概览

```
GET    /api/stats/overview                      项目/字数/知识库聚合统计
```

### 5.2 项目管理

```
POST   /api/projects                            创建论文项目
GET    /api/projects                            项目列表
GET    /api/projects/{id}                       项目详情
PUT    /api/projects/{id}                       更新项目
DELETE /api/projects/{id}                       删除项目
```

### 5.3 大纲管理

```
GET    /api/projects/{project_id}/outline           获取大纲树
PUT    /api/projects/{project_id}/outline           更新大纲树（整体替换）
POST   /api/projects/{project_id}/outline/generate  LLM 自动生成大纲
```

### 5.4 章节/段落

```
GET    /api/projects/{project_id}/sections/{section_id}        获取某节内容
POST   /api/projects/{project_id}/sections/{section_id}/write  触发单节 LLM 生成
```

### 5.5 知识库

```
POST   /api/knowledge/upload                    上传知识文档（multipart/form-data）
GET    /api/knowledge/documents                 知识文档列表
DELETE /api/knowledge/documents/{id}            删除文档及索引
POST   /api/knowledge/search                    知识库混合检索
GET    /api/knowledge/folders                   列出所有文件夹
POST   /api/knowledge/folders                   创建文件夹
PUT    /api/knowledge/folders/{id}              重命名文件夹
DELETE /api/knowledge/folders/{id}              删除文件夹
PUT    /api/knowledge/documents/{id}/move       移动文档到指定文件夹
```

### 5.6 自动驾驶

```
POST   /api/projects/{project_id}/autopilot/start    启动自动驾驶
POST   /api/projects/{project_id}/autopilot/pause    暂停
POST   /api/projects/{project_id}/autopilot/resume   恢复
GET    /api/projects/{project_id}/autopilot/stream   SSE 实时进度流
GET    /api/projects/{project_id}/autopilot/status   查询自动驾驶状态（刷新恢复）
```

### 5.7 引用管理

```
GET    /api/projects/{project_id}/citations          获取引用列表
PUT    /api/projects/{project_id}/citations/style    切换引用格式（gb7714 / apa / mla）
```

### 5.8 质量监控

```
GET    /api/projects/{project_id}/quality/report     获取质量审阅报告
```

### 5.9 知识广场（Knowledge Plaza）

```
GET    /api/projects/{project_id}/knowledge-links     列出项目的知识链接
POST   /api/projects/{project_id}/knowledge-links     创建知识链接（知识库文件夹/文风/提示词）
DELETE /api/projects/{project_id}/knowledge-links/{id} 删除知识链接
GET    /api/styles                                   获取全部 10 种内嵌文风模板
GET    /api/prompts                                  获取全部 10 种内嵌写作提示词
```

**链接请求体**：

```json
{
  "resource_id": "uuid",
  "resource_name": "资源名称（可选）",
  "link_type": "knowledge | style | prompt"
}
```

### 5.10 作品导出（v1.5.0 新增）

```
GET    /api/projects/{project_id}/export        导出完整作品为 Markdown 文件（触发浏览器下载）
```

**导出文档结构**：

```
# 论文标题

## 摘要
摘要内容...

**关键词**：关键词1；关键词2

*学科领域：xxx*
*引用格式：ieee*

---

## 第一章 引言
（章节正文…）

## 第二章 文献综述
（章节正文…）

---

*由 PenGen 自动生成 | 完成章节 5/6 | 目标字数 8000 | 当前字数 7200*
```

**后端处理流程**：

```
export_project handler
  ├─▶ 获取项目元数据（标题、摘要、关键词、学科、引用格式）
  ├─▶ 按 sort_order 排序的大纲节点
  ├─▶ 拼接 Markdown：
  │    ├─ # 标题
  │    ├─ ## 摘要 + 关键词
  │    ├─ 元信息（学科、引用格式）
  │    ├─ ## 各章节（按大纲层级生成标题前缀）
  │    │    └─ 嵌入 content（Markdown 正文）
  │    └─ 页脚统计（完成章节 / 字数）
  ├─▶ Content-Type: text/markdown; charset=utf-8
  └─▶ Content-Disposition: attachment; filename="论文标题.md"
```

### 5.11 LLM 引擎

```
POST   /api/v1/llm/test                          LLM 连接测试
GET    /api/v1/llm/config                       获取 LLM 配置
PUT    /api/v1/llm/config                       保存 LLM 配置
```

### 5.12 应用设置

```
GET    /api/settings                             获取全局应用设置
PUT    /api/settings                             更新全局应用设置
```

---

## 六、运行环境与启动方式

### 6.1 环境要求

- **Rust**：1.75+（后端编译）
- **Node.js**：18+（前端开发）
- **protoc**（Protocol Buffers 编译器）：21+（`lance-encoding` 依赖编译所需）
  - Windows 安装方式：`winget install Google.Protobuf`
  - Linux 安装方式：`sudo apt install protobuf-compiler`
  - macOS 安装方式：`brew install protobuf`
  - 验证命令：`protoc --version`
- **操作系统**：Windows / Linux / macOS

### 6.2 开发者启动

**后端**：

```bash
cd PenGen
# 配置环境变量
cp .env.example .env
# 编辑 .env 填写 LLM 凭证

# 编译并启动（首次编译较慢，约 3-5 分钟）
cargo run -p pengen-server
```

**前端**：

```bash
cd PenGen/frontend
npm install
npm run dev
```

### 6.3 启动后可用地址

| 地址                           | 说明                                 |
| ------------------------------ | ------------------------------------ |
| `http://127.0.0.1:8006`      | 后端 API                             |
| `http://127.0.0.1:8006/docs` | OpenAPI 交互文档（utoipa / Swagger） |
| `http://localhost:3001`      | 前端开发服务器                       |

### 6.4 Cloudflare Pages + Render 分开部署

**部署目标**：

- 前端：Cloudflare Pages，域名示例 `https://pengen.pages.dev`
- 后端：Render Web Service，域名示例 `https://pengen.onrender.com`

**后端（Render）关键点**：

1. 仓库根目录包含 `Dockerfile`，Render 选择 `Web Service` + `Docker`
2. Rust 依赖 `lance-encoding` 在构建阶段需要 `protoc`
3. `Dockerfile` 的 builder 阶段必须安装：
   - `protobuf-compiler`
   - `ca-certificates`
4. 本项目后端启动代码已兼容 Render，优先读取 `PORT` 环境变量监听端口
5. Render 部署成功后先验证：

```bash
GET https://<your-render-service>.onrender.com/health
```

若返回 `OK`，说明后端已正常启动。

**本次 Render 报错根因**：

- 错误表现：`lance-encoding` 自定义构建脚本失败，日志出现 `Could not find protoc`
- 根因：构建镜像内未安装 Protocol Buffers 编译器
- 修复方式：在 `Dockerfile` 的 `FROM rust:1.75 AS builder` 阶段执行 `apt-get update` 并安装 `protobuf-compiler`

**前端（Cloudflare Pages）关键点**：

1. `frontend/` 继续独立构建部署
2. 本地开发时仍使用 Vite 代理 `/api -> http://127.0.0.1:8006`
3. 生产环境不能继续依赖相对路径 `/api`
4. 生产环境必须配置 `VITE_API_BASE_URL=https://<your-render-service>.onrender.com`
5. 前端普通 API 与 SSE 地址都要复用该基地址

**推荐部署顺序**：

1. 先修复 Render Docker 构建问题
2. Render 成功上线后验证 `/health`
3. 再去 Cloudflare Pages 设置 `VITE_API_BASE_URL`
4. 重新构建 Pages 并进行联调

---

## 七、环境变量配置

完整环境变量配置以 `.env.example` 为准，核心变量如下：

### 7.1 LLM 凭证（至少配置一个）

| 变量                  | 说明                      |
| --------------------- | ------------------------- |
| `OPENAI_API_KEY`    | OpenAI API 密钥           |
| `OPENAI_BASE_URL`   | OpenAI 兼容 API 地址      |
| `ANTHROPIC_API_KEY` | Anthropic Claude API 密钥 |
| `ARK_API_KEY`       | 火山方舟 API 密钥         |
| `ARK_BASE_URL`      | 方舟 API 地址             |
| `ARK_MODEL`         | 方舟模型名                |
| `DEFAULT_MODEL`     | 默认使用的模型标识        |

### 7.2 存储

| 变量              | 说明                                            |
| ----------------- | ----------------------------------------------- |
| `DATABASE_URL`  | SQLite 数据库路径（默认：`data/pengen.db`）   |
| `LANCEDB_PATH`  | LanceDB 向量数据目录（默认：`data/lancedb/`） |
| `KNOWLEDGE_DIR` | 知识文档存储目录（默认：`data/knowledge/`）   |

### 7.3 日志

| 变量          | 说明                                                                                |
| ------------- | ----------------------------------------------------------------------------------- |
| `LOG_LEVEL` | 日志级别（`trace` / `debug` / `info` / `warn` / `error`，默认：`info`） |
| `LOG_FILE`  | 日志文件路径（默认：`logs/pengen.log`）                                           |

### 7.4 其他

| 变量                | 说明                                |
| ------------------- | ----------------------------------- |
| `SERVER_HOST`     | 服务监听地址（默认：`127.0.0.1`） |
| `SERVER_PORT`     | 服务监听端口（默认：`8006`）      |
| `CORS_ORIGINS`    | 允许的前端域名，逗号分隔            |
| `MAX_RETRY_COUNT` | 自动审阅失败最大重试次数（默认：3） |

### 7.5 前端生产环境变量（Cloudflare Pages）

| 变量                  | 说明                                                                |
| --------------------- | ------------------------------------------------------------------- |
| `VITE_API_BASE_URL` | 前端生产环境使用的后端根地址，例如 `https://pengen.onrender.com` |

**说明**：

- 本地开发阶段可不配置 `VITE_API_BASE_URL`，前端继续走 Vite 代理
- 生产部署到 Cloudflare Pages 时必须配置 `VITE_API_BASE_URL`
- 代码内部会自动拼接 `/api/...` 与 `/api/projects/{id}/autopilot/stream`
- `VITE_API_BASE_URL` 不要以 `/` 结尾，避免产生双斜杠

---

## 八、前端页面与组件

### 8.1 页面路由（v1.2.0 现状）

| 路由                        | 页面                         | 状态       | 说明                                             |
| --------------------------- | ---------------------------- | ---------- | ------------------------------------------------ |
| `/`                       | 项目仪表盘（Dashboard）      | ✅         | 论文项目卡片网格 + 搜索 + 新建项目模态框         |
| `/projects/:id`           | 写作工作台（Workbench）      | ✅         | 三栏布局：大纲 Tree + 编辑器 + SSE 日志/质量侧栏 |
| `/knowledge`              | 知识库管理（KnowledgeBase）  | ✅         | 拖拽上传 + 文档表格 + 检索测试面板               |
| `/projects/:id/citations` | 引用管理（CitationManager）  | ⏳ Phase 5 | 引用列表 + 格式预览                              |
| `/projects/:id/quality`   | 质量监控（QualityDashboard） | ⏳ Phase 5 | 论证/引用/风格图表                               |

### 8.2 核心组件（v1.2.0 已实现）

| 组件                      | 路径                                     | 说明                                                                                                     |
| ------------------------- | ---------------------------------------- | -------------------------------------------------------------------------------------------------------- |
| `AppLayout`             | `components/layout/AppLayout.tsx`      | 主布局（Header 含主题切换/设置/帮助/关于工具栏 + Sider 含 StatsSidebar + Content + KnowledgePlaza 弹窗） |
| `StatsSidebar`          | `components/sidebar/StatsSidebar.tsx`  | 数据概览（StatCard 内联）+ 阶段分布 + 快捷操作（新建项目/知识库/LLM 控制台/知识广场）+ 最近项目列表      |
| `KnowledgePlaza`        | `components/KnowledgePlaza.tsx`        | 知识广场弹窗（三 Tab：知识库文件夹 / 文风模板 / 写作提示词；卡片式多选 + 确认链接 / 取消链接）           |
| `EmptyState`            | `components/common/EmptyState.tsx`     | 空状态通用组件                                                                                           |
| `LoadingSpinner`        | `components/common/LoadingSpinner.tsx` | 加载中通用组件                                                                                           |
| `ErrorBoundaryFallback` | `components/common/ErrorBoundary.tsx`  | 错误回退通用组件                                                                                         |
| `Dashboard`             | `pages/Dashboard.tsx`                  | 首页仪表盘（项目卡片网格 + 搜索 + 新建模态框）                                                           |
| `KnowledgeBase`         | `pages/KnowledgeBase.tsx`              | 知识库（拖拽上传 Dragger + 文档表格 + 检索测试面板）                                                     |
| `WritingWorkbench`      | `pages/WritingWorkbench.tsx`           | 写作工作台（三栏：大纲 Tree + TextArea 编辑器 + SSE 日志/质量）                                          |

### 8.3 前端技术细节

| 层       | 选型                         | 版本 |
| -------- | ---------------------------- | ---- |
| 框架     | React                        | 18   |
| 语言     | TypeScript                   | 5    |
| 构建     | Vite                         | 5    |
| UI 库    | Ant Design                   | 5    |
| 图表     | ECharts（echarts-for-react） | 5    |
| 状态管理 | Zustand                      | 4    |
| 路由     | React Router                 | 6    |
| Markdown | react-markdown + remark-gfm  | 9    |

---

## 九、核心服务清单

### 9.1 应用层核心服务（pengen-application）

| 服务             | 模块           | 职责                                          |
| ---------------- | -------------- | --------------------------------------------- |
| ProjectService   | `project/`   | 论文项目 CRUD + 大纲管理                      |
| KnowledgeService | `knowledge/` | 文档上传 → 解析 → 分块 → 索引全流程编排    |
| OutlineService   | `outline/`   | 大纲自动生成（LLM 调用编排）                  |
| WritingService   | `writing/`   | 上下文装配 + LLM 流式段落生成                 |
| CitationService  | `citation/`  | 引用自动匹配 + 格式化输出                     |
| AutopilotDaemon  | `autopilot/` | 自动驾驶守护进程（阶段状态机）                |
| QualityService   | `quality/`   | 论证检查 + 引用检查 + 风格检查 + 陈词滥调扫描 |

### 9.2 基础设施层核心实现（pengen-infrastructure）

| 实现                | 模块                    | 职责                                |
| ------------------- | ----------------------- | ----------------------------------- |
| SqliteProjectRepo   | `persistence/`        | 项目/大纲/论点 SQLite 仓储          |
| SqliteKnowledgeRepo | `persistence/`        | 知识文档/分块 SQLite 仓储           |
| SqliteCitationRepo  | `persistence/`        | 引用注册表 SQLite 仓储              |
| LanceDbVectorStore  | `vector/`             | LanceDB 向量索引读写                |
| OpenAiClient        | `llm/`                | OpenAI 兼容协议 LLM 客户端（流式）  |
| AnthropicClient     | `llm/`                | Anthropic Claude 客户端（流式）     |
| DoubaoClient        | `llm/`                | 火山方舟 Doubao 客户端（流式）      |
| PdfParser           | `parser/`             | PDF 文本提取                        |
| DocxParser          | `parser/`             | Word 文档文本提取                   |
| HtmlParser          | `parser/`             | HTML 文本提取                       |
| SemanticChunker     | `chunker/`            | 语义分块（段落边界感知 + 滑动窗口） |
| Gb7714Formatter     | `citation_formatter/` | GB/T 7714 格式                      |
| ApaFormatter        | `citation_formatter/` | APA 7th 格式                        |
| MlaFormatter        | `citation_formatter/` | MLA 9th 格式                        |

---

## 十、设计理念对比（PlotPilot vs PenGen）

| 维度       | PlotPilot（墨枢）           | PenGen（笔枢）                     |
| ---------- | --------------------------- | ---------------------------------- |
| 定位       | 开源叙事引擎内核            | 开源学术写作引擎内核               |
| 输出物     | 小说章节                    | 论文 / 课题报告 / 教材             |
| 核心状态   | 人物档案、情节弧、伏笔      | 大纲树、论点图谱、引用注册表       |
| 知识注入   | 世界观设定库                | 本地知识库 RAG                     |
| 结构化约束 | 故事线 DAG                  | 论文大纲树                         |
| 质量监控   | 张力心电图、文风检测        | 论证连贯性、引用完整性、学术风格   |
| 风格管理   | 文风基准向量                | 学科声线锚点                       |
| 后端       | Python + FastAPI + DDD 四层 | Rust + Axum + Cargo Workspace 三层 |
| 前端       | Vue 3 + Naive UI + Tauri    | React 18 + Ant Design 5            |
| 向量存储   | ChromaDB / FAISS            | LanceDB（Rust 原生）               |

---

> **项目仓库**：[待创建]

---

## 十一、前端整改方案（v1.2.0）

> **状态**：Phase 1-6 全部完成 ✅ | **参考对标**：PlotPilot（墨枢）前端 v1.0.2
>
> **核心问题**：当前 PenGen 前端仅 3 个页面（项目管理表格、写作工作台、知识库管理），功能覆盖不足后端 API 设计的 30%，与 PlotPilot 前端（80+ 组件、完整侧边栏/设置/LLM 控制台/自动驾驶面板）差距显著。

### 11.1 现状差距分析

| 维度                   | PlotPilot（墨枢）                                                                                 | PenGen（笔枢）v1.2.0 现状                                                                                                                        | 差距等级 |
| ---------------------- | ------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------ | -------- |
| **页面数量**     | 6+ 页面（首页/工作台/人物/图谱/角色图/地点图）                                                    | 3 页面（仪表盘/工作台/知识库）                                                                                                                   | 🟡 中等  |
| **组件数量**     | 80+ 组件（autopilot/charts/knowledge/settings/stats/workbench 等）                                | 20+ 组件（layout/sidebar/dashboard/workbench/knowledge/common 等）                                                                               | 🟡 中等  |
| **左侧边栏**     | 数据概览 + 阶段分布 + 快捷操作按钮 + 折叠/展开                                                    | ✅ 数据概览 StatCard + 阶段分布 PhaseBar + 快捷操作 2×2 按钮组 + 折叠/展开                                                                      | 🟢 接近  |
| **快捷操作**     | 新建书目 / 刷新列表 / AI 控制台 / 提示词广场（4 个大按钮）                                        | ✅ 新建项目 / 知识库 / LLM 控制台 / 质量监控 按钮组                                                                                              | 🟢 接近  |
| **LLM 控制台**   | 完整 Provider 管理：多配置档案、厂商预设导入（OpenAI/Claude/Doubao 等）、运行时状态标签、一键测试 | ✅ Drawer 面板：4 厂商预设一键导入、多档案管理、启用/测试/删除、自定义配置、当前活跃状态卡片                                                     | 🟢 接近  |
| **集成式设置**   | 模态框多 Tab：外观&显示 / 写作偏好 / 全托管控制 / 模型引擎，支持插件扩展注册                      | ✅ 4 Tab 模态框：外观（主题/字号/侧边栏）、写作偏好（字数/引用/密度/自动保存）、全托管（重试/闸门/熔断/自动审阅）、模型引擎（多 Profile + 测试） | 🟢 接近  |
| **右侧质量栏**   | 固定悬浮质量指标（张力评分 77）、实时更新                                                         | ✅ 写作工作台右栏含全文进度 + 字数统计                                                                                                           | 🟡 中等  |
| **自动驾驶面板** | DAG 可视化画布 / 阶段进度条 / 熔断状态指示 / SSE 日志流 / 检查点时间线                            | ✅ SSE 日志流 + 阶段状态标签 + 启动/暂停按钮                                                                                                     | 🟡 中等  |
| **知识库**       | 文档上传 + 三元组图谱可视化 + JSON 视图 + 检索测试                                                | ✅ 拖拽上传 + 表格 + 检索测试面板 + 索引进度                                                                                                     | 🟢 接近  |
| **引用管理**     | —                                                                                                | ✅ CitationManager 页面（引用列表 + GB/APA/MLA 格式切换 + 详情预览面板 + 复制/导出）                                                             | 🟢 完成  |
| **质量监控**     | 张力心电图 + 文风漂移检测 + 陈词滥调扫描                                                          | ✅ QualityDashboard 页面（ECharts 四宫格：论证雷达 + 引用环形 + 风格折线 + 陈词柱状 + 各节明细表）                                               | 🟢 完成  |
| **API 层**       | 30+ API 模块（anti-ai/bible/cast/chapter/dag/engine/llmControl/settings 等）                      | ✅ 9 个 API 模块（project/knowledge/writing/citation/autopilot/quality/settings/llm）                                                            | 🟢 接近  |
| **状态管理**     | 9 个 Pinia Store（autopilotWorkspace/dag/theme/fontSize/settingsShell 等）                        | ✅ 6 个 Zustand Store（app/project/outline/autopilot/settings/quality）                                                                          | 🟢 接近  |
| **首页体验**     | 品牌标语 + 创建卡片（梗概输入/类型选择/篇幅档位）+ 书目卡片网格 + 搜索/批量删除                   | ✅ 项目卡片网格 + 搜索 + 新建模态框 + 删除确认                                                                                                   | 🟢 接近  |

### 11.2 整改架构总览

```
frontend/src/
├── api/                          # API 层重构（从单文件拆分为模块化）
│   ├── index.ts                  # 统一导出
│   ├── project.ts                # 项目 CRUD + 大纲
│   ├── knowledge.ts              # 知识库上传/文档/检索
│   ├── writing.ts                # 写作/段落生成/SSE 流
│   ├── citation.ts               # 引用管理
│   ├── autopilot.ts              # 自动驾驶控制/SSE
│   ├── quality.ts                # 质量报告
│   ├── settings.ts               # 设置读写
│   └── llm.ts                    # LLM 控制台
├── components/                   # 组件库（新增）
│   ├── layout/
│   │   ├── AppLayout.tsx         # 主布局（Header + Sider + Content）
│   │   ├── AppHeader.tsx         # 顶栏（品牌名 + 设置按钮 + 全局状态）
│   │   └── AppSider.tsx          # 左侧边栏（数据概览 + 快捷操作）
│   ├── sidebar/
│   │   ├── StatsSidebar.tsx      # 数据概览侧边栏（对标 PlotPilot StatsSidebar）
│   │   ├── StatCard.tsx          # 统计卡片（项目数/总字数/引用数）
│   │   ├── QuickActions.tsx      # 快捷操作按钮组
│   │   └── StageDistribution.tsx # 各阶段论文分布
│   ├── dashboard/
│   │   ├── Dashboard.tsx         # 首页仪表盘（替代 ProjectList）
│   │   ├── CreateProjectCard.tsx # 新建论文卡片（标题/学科/引用格式/目标字数）
│   │   └── ProjectCardGrid.tsx   # 项目卡片网格（含状态标签/进度/操作）
│   ├── workbench/
│   │   ├── OutlinePanel.tsx      # 大纲树面板（Ant Design Tree，可拖拽/右键）
│   │   ├── WritingArea.tsx       # 写作主区域（Markdown 渲染 + 引用高亮）
│   │   ├── AutopilotPanel.tsx    # 自动驾驶控制栏（启动/暂停/恢复/阶段进度）
│   │   ├── AutopilotStream.tsx   # SSE 实时日志流
│   │   ├── SectionEditor.tsx     # 单节编辑器
│   │   └── QualitySidebar.tsx    # 右侧质量指标悬浮栏
│   ├── knowledge/
│   │   ├── UploadZone.tsx        # 拖拽上传区（PDF/Word/HTML/TXT）
│   │   ├── DocumentTable.tsx     # 文档列表（增强版）
│   │   └── SearchTestPanel.tsx   # 检索测试面板
│   ├── citation/
│   │   ├── CitationTable.tsx     # 引用列表
│   │   └── CitationPreview.tsx   # 格式预览切换
│   ├── quality/
│   │   ├── QualityDashboard.tsx  # 质量监控总览
│   │   ├── ArgumentChart.tsx     # 论证完整性雷达图
│   │   └── StyleTrendChart.tsx   # 学术风格趋势图
│   ├── settings/
│   │   ├── AppSettingsModal.tsx  # 集成式设置模态框
│   │   ├── sections/
│   │   │   ├── AppearanceSection.tsx    # 外观 & 显示（主题/字号）
│   │   │   ├── WritingPrefsSection.tsx  # 写作偏好（目标字数/引用密度）
│   │   │   ├── AutopilotSection.tsx     # 自动驾驶配置（重试阈值/审阅闸门）
│   │   │   └── LLMEngineSection.tsx     # 模型引擎（Provider/Key/模型选择）
│   │   └── registry.ts            # 设置分区注册表（支持插件扩展）
│   ├── llm/
│   │   ├── LLMControlPanel.tsx   # LLM 控制台主面板
│   │   ├── ProviderProfile.tsx   # 单个 Provider 配置卡片
│   │   └── PresetImport.tsx      # 厂商预设导入（OpenAI/Claude/Doubao）
│   └── common/
│       ├── EmptyState.tsx        # 统一空状态
│       ├── LoadingSpinner.tsx    # 统一加载态
│       └── ErrorBoundary.tsx     # 错误边界
├── stores/                       # Zustand 状态管理（新增）
│   ├── useAppStore.ts           # 全局应用状态（主题/侧边栏折叠/设置开关）
│   ├── useProjectStore.ts       # 项目列表/当前选中项目
│   ├── useOutlineStore.ts       # 大纲树状态
│   ├── useAutopilotStore.ts     # 自动驾驶运行状态/SSE 连接
│   ├── useSettingsStore.ts      # 设置持久化
│   └── useQualityStore.ts       # 质量指标缓存
├── pages/                        # 页面（重构）
│   ├── Dashboard.tsx             # 首页（替代原 ProjectList）
│   ├── Workbench.tsx             # 写作工作台（大幅增强）
│   ├── KnowledgeBase.tsx         # 知识库管理（增强）
│   ├── CitationManager.tsx       # 引用管理（新增）
│   └── QualityDashboard.tsx      # 质量监控（新增）
├── hooks/                        # 自定义 Hooks（新增）
│   ├── useAutopilotSSE.ts        # SSE 自动驾驶流连接
│   ├── useProjectStats.ts        # 项目统计轮询
│   └── useSettings.ts            # 设置读写 Hook
├── types/                        # TypeScript 类型定义（新增）
│   ├── project.ts
│   ├── knowledge.ts
│   ├── autopilot.ts
│   ├── quality.ts
│   ├── settings.ts
│   └── llm.ts
├── utils/                        # 工具函数（新增）
│   ├── format.ts                 # 格式化（字数/日期）
│   └── constants.ts              # 常量（引用格式枚举/阶段枚举等）
├── App.tsx                       # 路由入口（简化为纯路由）
├── main.tsx                      # 入口
└── vite.config.ts                # Vite 配置
```

### 11.3 分模块整改详解

#### 11.3.1 左侧边栏改造（StatsSidebar）

**现状问题**：

- 当前 `App.tsx` 的 Sider 仅包含 3 个 Menu 导航项（项目管理/知识库/写作工作台），无任何数据展示
- 无折叠/展开能力
- 无快捷操作入口
- 无数据概览统计

**整改目标**（对齐 PlotPilot `StatsSidebar.vue`）：

```
┌─────────────────────────────┐
│ ✦ PenGen                   │ [◀]  ← 品牌 Header（渐变背景）
│   笔枢 · 学术写作引擎        │      ← 可折叠
├─────────────────────────────┤
│ 📊 数据概览            [↻]  │
│ ┌─────────────────────┐    │
│ │ 论文项目    5  篇    │    │  ← StatCard × N
│ │ 总字数    12.3万 字   │    │
│ │ 引用文献    89  条    │    │
│ └─────────────────────┘    │
│                             │
│ 各阶段论文                   │  ← StageDistribution
│ ┌─────────────────────┐    │
│ ● 规划中        2      │    │  ← 彩色圆点 + 名称 + 计数
│ ● 写作中        2      │    │
│ ● 审稿中        1      │    │
│ ○ 已完成        0      │    │
│ └─────────────────────┘    │
│                             │
│ ⚡ 快捷操作                  │  ← QuickActions
│ ┌──────────┐ ┌──────────┐  │
│ │+ 新建论文 │ │🔄 刷新   │  │  ← 2×2 网格按钮
│ ├──────────┤ ├──────────┤  │
│ │🤖 AI控制台│ │⚙️ 应用设置│  │
│ └──────────┘ └──────────┘  │
│                             │
│ ─────────────────────────── │
│ 🕐 3分钟前    📖 手册链接   │  ← Footer（更新时间 + 文档）
└─────────────────────────────┘
```

**关键设计规范**：

| 属性        | 规格                                                                  |
| ----------- | --------------------------------------------------------------------- |
| 宽度        | 展开 300px / 折叠 52px                                                |
| 定位        | `position: fixed; left: 0; top: 0; height: 100vh`                   |
| z-index     | 100（高于内容区）                                                     |
| 品牌 Header | 渐变背景（`linear-gradient(135deg, #1e40af, #7c3aed)`），高度 100px |
| 折叠动效    | `transition: width 0.22s cubic-bezier(0.4, 0, 0.2, 1)`              |
| 数据刷新    | 点击 ↻ 按钮 + 首次加载自动请求 `/api/v1/stats/overview`            |
| 统计卡片    | 垂直堆叠，图标 + 标题 + 数值 + 单位                                   |
| 阶段分布    | 圆点颜色编码（蓝=规划中/橙=写作中/紫=审稿中/绿=已完成）               |
| 快捷操作    | 2×2 网格，圆角 16px，品牌渐变色                                      |
| Footer      | 底部固定，显示最后更新时间 + 手册链接                                 |

**子组件清单**：

| 组件                  | 职责               | Props                                                          |
| --------------------- | ------------------ | -------------------------------------------------------------- |
| `StatCard`          | 单个统计指标卡片   | `title`, `value`, `icon`, `unit`, `loading`          |
| `StageDistribution` | 各阶段论文分布列表 | `stages: Record<string, number>`                             |
| `QuickActions`      | 快捷操作按钮组     | `onCreate`, `onRefresh`, `onOpenLLM`, `onOpenSettings` |

**API 依赖**：

```typescript
// 新增后端接口：GET /api/v1/stats/overview
interface StatsOverview {
  total_projects: number;
  total_words: number;
  total_citations: number;
  projects_by_stage: Record<string, number>;  // { planning: 2, writing: 2, ... }
}
```

#### 11.3.2 首页仪表盘改造（Dashboard）

**现状问题**：

- 当前 `ProjectList.tsx` 是一个空白 Ant Design Table，无数据时仅显示 "No data"
- 无品牌展示、无创建引导、无搜索/筛选
- 与 PlotPilot 首页（品牌标语 + 创建卡片 + 书目网格）体验差距巨大

**整改目标**：

```
┌──────────────────────────────────────────────────────────┐
│                        [⚙️ 设置]                          │  ← 右上角设置按钮
│                                                          │
│          笔枢 · 学术写作工作台                            │  ← 品牌标题
│   输入论文标题与学科领域，大纲与正文由后台自动编排推进…      │  ← 品牌副标
│                                                          │
│  ┌──────────────────────────────────────────────────┐   │
│  │ ✨ 新建论文项目                          [高级 ▼] │   │  ← 创建卡片
│  │                                                  │   │
│  │ ┌────────────────────────────────────────────┐  │   │
│  │ │ 论文标题（必填）                            │  │   │
│  │ │ 例如：基于深度学习的自然语言处理技术研究     │  │   │
│  │ └────────────────────────────────────────────┘  │   │
│  │                                                  │   │
│  │ 学科领域：[计算机科学 ▼]  引用格式：(●)GB/T 7714  │   │
│  │ 目标篇幅：(●) 本科论文(5000) ( ) 硕士(15000) …    │   │
│  │                                                  │   │
│  │                              [✨ 建档并进入工作台] │   │
│  └──────────────────────────────────────────────────┘   │
│                                                          │
│  我的项目                           5 篇    [🔍 搜索…]   │
│  ┌─────────┐ ┌─────────┐ ┌─────────┐ ┌─────────┐       │
│  │ ● NLP研究│ │ ● 教育  │ │ ○ 机器  │ │ ○ 医学  │       │  ← 卡片网格
│  │ 写作中   │ │ 审稿中  │ │ 规划中  │ │ 规划中  │       │
│  │ 3.2万字  │ │ 1.8万字  │ │ 0 字    │ │ 0 字    │       │
│  │ [✏️][🗑️]│ │ [✏️][🗑️]│ │ [✏️][🗑️]│ │ [✏️][🗑️]│       │
│  └─────────┘ └─────────┘ └─────────┘ └─────────┘       │
│                                                          │
│  还有 12 篇未展示          [查看全部 17 篇]              │  ← 折叠提示
└──────────────────────────────────────────────────────────┘
```

**关键交互**：

| 交互     | 行为                                       |
| -------- | ------------------------------------------ |
| 点击卡片 | 进入写作工作台（`/projects/:id`）        |
| 高级展开 | 显示自定义章节数/每章字数/关键词等详细字段 |
| 搜索     | 实时过滤项目卡片（按标题/学科）            |
| 批量删除 | 勾选多个卡片 → 批量删除确认弹窗           |
| 空状态   | 显示引导插画 + "创建第一篇论文" CTA 按钮   |

#### 11.3.3 写作工作台改造（Workbench）

**现状问题**：

- 当前 `WritingWorkbench.tsx` 仅有一个 Select 选择器 + 一个启动按钮 + 简单的大纲列表
- 大纲是扁平 div 列表而非树形结构
- 正文预览区只是简单的 `whiteSpace: pre-wrap`
- 无 Markdown 渲染、无引用高亮、无 SSE 进度流
- 无右侧质量栏、无自动驾驶阶段可视化

**整改目标**（三栏布局）：

```
┌─────────────────────────────────────────────────────────────────┐
│  ← 返回    基于深度学习的NLP技术研究    [写作中]   [⚙️]    │ 77 │
│                                    品牌副标/状态    设置   质量│  ← 顶栏
├──────────┬──────────────────────────────┬───────────────────────┤
│          │                              │                       │
│ 📄 大纲   │  ✨ 第一章 · 引言             │   📊 质量概览          │  ← 左
│          │                              │                       │  │ 中
│ ▶ 1.引言  │  ┌──────────────────────┐   │   论证连贯性  ██████░░ 65%│  │ 右
│   ▶ 1.1   │  │                      │   │   引用覆盖率  ████████░ 82%│
│     1.1.1 │  │  Markdown 正文渲染    │   │   风格一致性  █████████ 92%│
│   ▶ 1.2   │  │  [引用1] 高亮标记      │   │                       │
│     1.2.1 │  │  [引用2] 高亮标记      │   │   📈 论证雷达图        │
│ ▶ 2.相关工 │  │                      │   │          ⬡           │
│   ▶ 2.1   │  │                      │   │                       │
│ ▶ 3.方法   │  └──────────────────────┘   │   📉 风格趋势折线      │
│ ▶ 4.实验   │                              │                       │
│ ▶ 5.结论   │  ──────────────────────      │                       │
│          │  ⚡ 自动驾驶控制栏             │                       │
│          │  [▶ 启动] [⏸ 暂停] [▶︎ 恢复]  │                       │
│          │  阶段: 逐节生成 │ 进度: 3/12   │                       │
│          │  ══════════════════ 25%       │                       │
│          │                              │                       │
│          │  📋 SSE 实时日志               │                       │
│          │  > [18:01] 开始生成 1.1.1 节   │                       │
│          │  > [18:02] RAG 检索命中 5 条   │                       │
│          │  > [18:03] 引用匹配完成 3 条   │                       │
└──────────┴──────────────────────────────┴───────────────────────┘
```

**三栏布局规格**：

| 栏             | 宽度       | 内容                                                 | 可折叠 |
| -------------- | ---------- | ---------------------------------------------------- | ------ |
| 左栏（大纲）   | 280px 固定 | Ant Design Tree（可拖拽排序/右键菜单/AI 生成子节点） | 是     |
| 中栏（写作区） | flex-1     | Markdown 编辑器/预览 + 自动驾驶控制栏 + SSE 日志     | 否     |
| 右栏（质量）   | 300px 固定 | 质量评分 + ECharts 图表                              | 是     |

**大纲面板（OutlinePanel）增强**：

| 功能     | 说明                                                           |
| -------- | -------------------------------------------------------------- |
| 树形结构 | Ant Design `Tree` 组件，支持 `treeData` + `switcherIcon` |
| 拖拽排序 | `draggable` 属性，拖拽后调用 `PUT /outline` 更新顺序       |
| 右键菜单 | 生成子节点 / 重命名 / 删除 / AI 续写此节                       |
| 状态标识 | 每节点前彩色圆点（待生成/生成中/已完成/审阅不通过）            |
| 字数统计 | 每节点旁显示已写字数 / 目标字数                                |
| 引用计数 | 显示该节已匹配的引用数量                                       |
| 选中高亮 | 点击节点 → 中栏滚动到对应内容                                 |

**自动驾驶控制栏（AutopilotPanel）**：

| 元素       | 说明                                           |
| ---------- | ---------------------------------------------- |
| 启动按钮   | 调用 `POST /autopilot/start`，禁用直到响应   |
| 暂停按钮   | 调用 `POST /autopilot/pause`                 |
| 恢复按钮   | 调用 `POST /autopilot/resume`                |
| 阶段指示器 | 当前所处阶段文字标签（大纲生成/逐节生成/输出） |
| 进度条     | 已完成节数 / 总节数百分比                      |
| 熔断状态   | 连续失败次数 / 阈值，超限红色警告              |
| Token 计费 | 累计消耗 Token 数 + 估算费用                   |

**SSE 日志流（AutopilotStream）**：

```
连接: EventSource('/api/v1/projects/:id/autopilot/stream')
事件类型:
  - phase_change     → { phase: 'section_writing', section_id: 'xxx' }
  - section_start    → { section_title: '1.1.1', target_words: 800 }
  - section_progress → { current_words: 320, percent: 40 }
  - section_complete → { words: 780, citations_matched: 3, quality_score: 85 }
  - citation_match   → { text: "[1]", source: "Zhang et al. 2023" }
  - review_result    → { passed: true, score: 88, issues: [] }
  - error            → { message: "...", retry_count: 1 }
  - checkpoint       → { phase: 'section_writing', data: {...} }
```

**右侧质量栏（QualitySidebar）**：

| 模块       | 图表类型                | 数据来源                                       |
| ---------- | ----------------------- | ---------------------------------------------- |
| 论证连贯性 | 雷达图（ECharts Radar） | `GET /quality/report` → `argument_scores` |
| 引用覆盖率 | 环形图（ECharts Pie）   | 同上 →`citation_coverage`                   |
| 学术风格   | 折线图（ECharts Line）  | 同上 →`style_trend`                         |
| 总分卡片   | 大号数字 + 趋势箭头     | 综合计算                                       |

#### 11.3.4 LLM 控制台（LLM Control Panel）

**现状问题**：完全缺失。用户无法在前端查看/切换/测试 LLM 配置。

**整改目标**（对齐 PlotPilot `LLMControlPanel.vue`）：

```
┌─────────────────────────────────────────────────────────────┐
│ LLM 控制台                              [刷新] [保存配置]    │
│                                                             │
│ 一个面板统一管理 OpenAI / Claude / 火山方舟 及所有兼容网关。 │
│ 运行中: Doubao  |  模型: doubao-seed-2-0-mini  |  协议: oai  │
│                                                             │
│ ⚠️ 当前未配置可用模型，运行时会退回 MockProvider              │
│                                                             │
│ ── 导入厂商预设 ──────────────────────────────────────────  │
│ 一键生成常用厂商配置草稿，再填 Key 即可测试。                  │
│ ┌──────────┐ ┌──────────┐ ┌──────────┐ ┌──────────┐       │
│ │ OpenAI   │ │ Anthropic│ │ 火山方舟  │ │ 自定义   │       │
│ │ oai协议  │ │ claude   │ │ doubao   │ │ 兼容网关  │       │
│ │ gpt-4o   │ │ claude-4 │ │ seed-2.0 │ │ 自定义   │       │
│ │ api...   │ │ api...   │ │ ark...   │ │ base URL │       │
│ └──────────┘ └──────────┘ └──────────┘ └──────────┘       │
│                                                             │
│ ┌─ 配置档案 ─────────────┐  ┌─ 当前配置详情 ─────────────┐ │
│ │ ● default (活跃)       │  │                             │ │
│ │   backup-key           │  │ Provider: [火山方舟    ▼]  │ │
│ │   gpt4o-fallback       │  │ API Key:   [••••••••] 👁   │ │
│ │                        │  │ Base URL:  [ark...      ]  │ │
│ │ [+ 新增]               │  │ Model:     [seed-2.0   ▼]  │ │
│ └────────────────────────┘  │ Temperature: [0.7    ---]  │ │
│                             │ Max Tokens: [4096 ------]  │ │
│                             │                             │ │
│                             │ [🧪 发送测试请求]           │ │
│                             │ 响应: {"choices":[...]}     │ │
│                             └─────────────────────────────┘ │
└─────────────────────────────────────────────────────────────┘
```

**核心功能**：

| 功能       | 说明                                                  |
| ---------- | ----------------------------------------------------- |
| 多档案管理 | 支持保存多组 Provider 配置，随时切换活跃档案          |
| 厂商预设   | 一键导入 OpenAI / Claude / Doubao 的推荐配置模板      |
| 运行时状态 | 显示当前实际使用的 Provider / 模型 / 协议             |
| 测试请求   | 在面板内直接发送测试 prompt，查看原始响应             |
| Mock 警告  | 未配置有效 Key 时显示警告横幅                         |
| 配置持久化 | 保存到后端 `POST /settings/llm` 或本地 localStorage |

**厂商预设定义**：

```typescript
interface LLMPreset {
  key: string;           // 'openai' | 'anthropic' | 'doubao' | 'custom'
  label: string;         // 显示名称
  protocol: string;      // 'openai' | 'anthropic'
  default_model: string; // 默认模型
  default_base_url?: string; // 默认 API 地址
}
```

#### 11.3.5 集成式设置模态框（App Settings Modal）

**现状问题**：完全缺失。用户无法调整任何前端或后端参数。

**整改目标**（对齐 PlotPilot `AppSettingsModal.vue` + 注册表模式）：

```
┌─────────────────────────────────────────────────────────────┐
│  应用                                              [×]     │
│  设  置                                                    │
├──────────┬────────────────────────────────────────────────┤
│          │                                                │
│ 外观 & 显 │  配色主题、界面字号与实时预览                   │  ← Tab 1
│ 示        │  ┌─────────┬─────────┬─────────┬─────────┐   │
│          │  │ ○ 浅色  │ ● 深色  │ ○ 暗金  │ ○ 跟随系统│   │
│ 写作偏    │  └─────────┴─────────┴─────────┴─────────┘   │
│ 好        │                                                │
│          │  界面字号                                        │  ← Tab 2
│ 全托管控  │  ┌───────┐ ┌────────┐ ┌────────┐ ┌────────┐  │
│ 制        │  │ Aa 较小│ │Aa 默认  │ │Aa 较大  │ │Aa 特大  │  │
│          │  │ 87.5% │ │ 100%   │ │112.5%  │ │ 125%   │  │
│ 模型引擎  │  └───────┴────────┴────────┴────────┘        │
│          │                                                │
│          │  目标字数预览（实时联动字号缩放）                 │
│          │  ═════════════════════════════════ 68%         │
├──────────┴────────────────────────────────────────────────┤
│                                             [取消] [确定]  │
└─────────────────────────────────────────────────────────────┘
```

**设置分区注册表**（支持插件扩展）：

```typescript
// settings/registry.ts
interface SettingsSectionMeta {
  id: string;              // 唯一标识
  label: string;           // Tab 显示名称
  description?: string;    // 右侧面板顶部说明文字
  order: number;           // 排序（越小越靠前）
  component: () => Promise<{ default: Component }>; // 懒加载
}

// 内置四个分区
const BUILTIN_SECTIONS: SettingsSectionMeta[] = [
  {
    id: 'appearance',
    label: '外观 & 显示',
    description: '配色主题、界面字号与实时预览',
    order: 10,
    component: () => import('./sections/AppearanceSection'),
  },
  {
    id: 'writing',
    label: '写作偏好',
    description: '目标字数、引用密度、章节落盘格式',
    order: 20,
    component: () => import('./sections/WritingPrefsSection'),
  },
  {
    id: 'autopilot',
    label: '全托管控制',
    description: '重试阈值、审阅闸门、熔断保护参数',
    order: 30,
    component: () => import('./sections/AutopilotSection'),
  },
  {
    id: 'llm-engine',
    label: '模型引擎',
    description: '多 Provider 端点配置；统一或独立 API Key',
    order: 40,
    component: () => import('./sections/LLMEngineSection'),
  },
];
```

**各分区详细配置项**：

**Tab 1：外观 & 显示**

| 配置项                | 类型       | 默认值    | 说明                                         |
| --------------------- | ---------- | --------- | -------------------------------------------- |
| `theme`             | Select     | `light` | `light` / `dark` / `system`            |
| `font_scale`        | RadioGroup | `100%`  | `87.5%` / `100%` / `112.5%` / `125%` |
| `sidebar_collapsed` | Boolean    | `false` | 侧边栏默认折叠                               |
| `preview_text`      | TextArea   | —        | 实时预览区域，展示字号效果                   |

**Tab 2：写作偏好**

| 配置项                     | 类型        | 默认值     | 说明                                      |
| -------------------------- | ----------- | ---------- | ----------------------------------------- |
| `default_target_words`   | InputNumber | `8000`   | 新建项目默认目标字数                      |
| `default_citation_style` | Select      | `gb7714` | 默认引用格式                              |
| `citation_density`       | Slider      | `medium` | 引用密度：`low` / `medium` / `high` |
| `auto_save_interval`     | InputNumber | `30`     | 自动保存间隔（秒）                        |

**Tab 3：全托管控制**

| 配置项                    | 类型        | 默认值   | 说明                      |
| ------------------------- | ----------- | -------- | ------------------------- |
| `max_retry_count`       | InputNumber | `3`    | 单节最大重试次数          |
| `review_threshold`      | Slider      | `75`   | 审阅通过分数阈值（0-100） |
| `circuit_breaker_limit` | InputNumber | `5`    | 连续失败熔断阈值          |
| `enable_auto_review`    | Switch      | `true` | 是否启用自动审阅          |

**Tab 4：模型引擎**

| 配置项                             | 类型      | 默认值      | 说明                  |
| ---------------------------------- | --------- | ----------- | --------------------- |
| `profiles`                       | Profile[] | `[]`      | Provider 配置档案列表 |
| `active_profile_id`              | string    | `default` | 当前活跃档案 ID       |
| `default_model`                  | string    | —          | 默认使用的模型标识    |
| （复用 LLM Control Panel 内部 UI） |           |             |                       |

#### 11.3.6 知识库页面增强

**现状问题**：

- 当前 `KnowledgeBase.tsx` 使用手动表单添加文档（粘贴文件名/路径/内容），非真实文件上传
- 无拖拽上传区
- 无检索测试功能
- 无分块预览/索引状态可视化

**整改目标**：

| 功能         | 说明                                                                                        | 组件                                        |
| ------------ | ------------------------------------------------------------------------------------------- | ------------------------------------------- |
| 拖拽上传     | 支持 PDF/Word/HTML/TXT 拖拽到上传区，调用 `POST /knowledge/upload`（multipart/form-data） | `UploadZone`（Ant Design Upload.Dragger） |
| 文档列表增强 | 表格增加：索引状态图标、分块数进度条、上传时间、文件大小预览                                | `DocumentTable`                           |
| 分块预览     | 点击某文档 → Drawer 展示所有 chunk 内容 + 向量 ID                                          | `ChunkPreviewDrawer`                      |
| 检索测试     | 输入查询文本 → 展示混合检索结果（相似度分数 + 来源片段高亮）                               | `SearchTestPanel`                         |
| 批量操作     | 批量删除 / 批量重新索引                                                                     | Table rowSelection                          |

**UploadZone 设计**：

```
┌─────────────────────────────────────────────┐
│                                             │
│         📄 点击或拖拽文件到此区域             │
│                                             │
│    支持 PDF / Word (DOCX) / HTML / TXT       │
│                                             │
│         单次最多 10 个文件，每个 ≤ 50MB      │
│                                             │
└─────────────────────────────────────────────┘
```

#### 11.3.7 引用管理页面（CitationManager）— 新增

**现状**：完全未实现。

**整改目标**：

```
┌──────────────────────────────────────────────────────────┐
│  引用管理                    格式: [(●)GB/T 7714 ▼]      │
├──────────────────────────────────────────────────────────┤
│                                                          │
│  ┌────────────────────────────────────────────────────┐  │
│  │ [1] Zhang, Y., Li, X., & Wang, Z. (2023). Deep     │  │
│  │     learning for natural language processing.       │  │
│  │     Journal of CS, 45(3), 234-256.                 │  │
│  │     doi:10.1234/jcs.2023.045                       │  │
│  │     使用次数: 3 | 来源: paper1.pdf                  │  │
│  └────────────────────────────────────────────────────┘  │
│                                                          │
│  ┌────────────────────────────────────────────────────┐  │
│  │ [2] Liu, H., et al. (2024). Transformer-based...   │  │
│  └────────────────────────────────────────────────────┘  │
│                                                          │
│  共 89 条引用                             [导出参考文献]  │
└──────────────────────────────────────────────────────────┘
```

**核心功能**：

| 功能     | 说明                                                       |
| -------- | ---------------------------------------------------------- |
| 引用列表 | 表格展示所有引用条目（格式化文本/作者/年份/来源/使用次数） |
| 格式切换 | 顶部 Select 切换 GB/T 7714 / APA / MLA，实时重新格式化预览 |
| 导出     | 一键导出完整参考文献列表（.txt/.bib/.rtf）                 |
| 来源追溯 | 点击引用 → 高亮显示正文中所有引用点位置                   |

#### 11.3.8 质量监控页面（QualityDashboard）— 新增

**现状**：完全未实现。

**整改目标**（四宫格图表布局）：

```
┌──────────────────────────────────────────────────────────┐
│  学术质量监控                              [🔄 刷新]     │
├──────────────────────┬───────────────────────────────────┤
│                      │                                   │
│   论证完整性雷达图     │     引用覆盖率环形图               │
│                      │                                   │
│   ⬡ 主张→论据  72%   │     ○ 已引用 82%                  │
│     论据→来源  68%   │     ○ 未匹配 18%                  │
│     逻辑链    81%   │                                   │
│     来源有效性 75%  │                                   │
│                      │                                   │
├──────────────────────┼───────────────────────────────────┤
│                      │                                   │
│   学术风格趋势折线    │     陈词滥调扫描结果               │
│                      │                                   │
│   │    ＼／           │     ⚠️ "随着...的发展" × 3       │
│   │  ／    ＼         │     ⚠️ "众所周知" × 2            │
│   │／      ＼___     │     ✅ 无语义重复表达             │
│   └────────────→     │                                   │
│    第1节 第3节 第5节  │     综合评分: 82/100              │
└──────────────────────┴───────────────────────────────────┘
```

**图表技术栈**：ECharts 5（`echarts-for-react`），与 PlotPilot 保持一致。

### 11.4 Zustand 状态管理架构

**现状问题**：所有状态散落在各组件的 `useState` 中，无全局 Store，无跨组件共享。

**整改后的 Store 架构**：

```
stores/
├── useAppStore.ts          # 全局应用状态
│   theme: 'light' | 'dark'
│   sidebarCollapsed: boolean
│   settingsModalVisible: boolean
│   llmPanelVisible: boolean
│   fontScale: number
│
├── useProjectStore.ts      # 项目状态
│   projects: ProjectItem[]
│   currentProjectId: string | null
│   loading: boolean
│   → loadProjects(), createProject(), deleteProject()
│
├── useOutlineStore.ts      # 大纲状态
│   outlineNodes: OutlineNode[]
│   selectedNodeId: string | null
│   expandedKeys: string[]
│   → loadOutline(), updateNode(), reorderNodes()
│
├── useAutopilotStore.ts    # 自动驾驶状态
│   isRunning: boolean
│   currentPhase: Phase
│   currentSectionId: string | null
│   progress: number         // 0-100
│   logs: LogEntry[]
│   errorCount: number
│   tokenUsed: number
│   → connectSSE(), start(), pause(), resume()
│
├── useSettingsStore.ts     # 设置状态（持久化到 localStorage）
│   appearance: AppearanceConfig
│   writingPrefs: WritingPrefs
│   autopilotConfig: AutopilotConfig
│   llmProfiles: LLMProfile[]
│   → load(), save(), reset()
│
└── useQualityStore.ts      # 质量数据缓存
    report: QualityReport | null
    lastUpdated: Date | null
    → loadReport()
```

### 11.5 API 层扩展计划

**现状**：`api.ts` 仅 8 个函数，覆盖项目 CRUD / 大纲 / 知识库基础操作。

**扩展后完整 API 模块**：

| 模块                   | 函数                    | 方法             | 对应后端路由                                 |
| ---------------------- | ----------------------- | ---------------- | -------------------------------------------- |
| **project.ts**   | `listProjects`        | GET              | `/api/v1/projects`                         |
|                        | `createProject`       | POST             | `/api/v1/projects`                         |
|                        | `getProject`          | GET              | `/api/v1/projects/:id`                     |
|                        | `updateProject`       | PUT              | `/api/v1/projects/:id`                     |
|                        | `deleteProject`       | DELETE           | `/api/v1/projects/:id`                     |
|                        | `getOutline`          | GET              | `/api/v1/projects/:id/outline`             |
|                        | `updateOutline`       | PUT              | `/api/v1/projects/:id/outline`             |
|                        | `generateOutline`     | POST             | `/api/v1/projects/:id/outline/generate`    |
| **knowledge.ts** | `uploadDocument`      | POST（FormData） | `/api/v1/knowledge/upload`                 |
|                        | `listDocuments`       | GET              | `/api/v1/knowledge/documents`              |
|                        | `deleteDocument`      | DELETE           | `/api/v1/knowledge/documents/:id`          |
|                        | `searchKnowledge`     | POST             | `/api/v1/knowledge/search`                 |
| **writing.ts**   | `getSection`          | GET              | `/api/v1/projects/:id/sections/:sid`       |
|                        | `writeSection`        | POST             | `/api/v1/projects/:id/sections/:sid/write` |
| **citation.ts**  | `getCitations`        | GET              | `/api/v1/projects/:id/citations`           |
|                        | `updateCitationStyle` | PUT              | `/api/v1/projects/:id/citations/style`     |
| **autopilot.ts** | `startAutopilot`      | POST             | `/api/v1/projects/:id/autopilot/start`     |
|                        | `pauseAutopilot`      | POST             | `/api/v1/projects/:id/autopilot/pause`     |
|                        | `resumeAutopilot`     | POST             | `/api/v1/projects/:id/autopilot/resume`    |
|                        | `getAutopilotStream`  | SSE              | `/api/v1/projects/:id/autopilot/stream`    |
| **quality.ts**   | `getQualityReport`    | GET              | `/api/v1/projects/:id/quality/report`      |
| **settings.ts**  | `getSettings`         | GET              | `/api/v1/settings`                         |
|                        | `saveSettings`        | PUT              | `/api/v1/settings`                         |
| **stats.ts**     | `getStatsOverview`    | GET              | `/api/v1/stats/overview`                   |
| **llm.ts**       | `getLLMConfig`        | GET              | `/api/v1/llm/config`                       |
|                        | `saveLLMConfig`       | PUT              | `/api/v1/llm/config`                       |
|                        | `testLLMConnection`   | POST             | `/api/v1/llm/test`                         |

### 11.6 路由结构调整

**现状**：

```
/               → ProjectList（表格页）
/knowledge      → KnowledgeBase
/write          → WritingWorkbench（需 ?projectId=xxx 参数）
```

**整改后**：

```
/                         → Dashboard（首页仪表盘）
/projects/:id             → Workbench（写作工作台，三栏布局）
/projects/:id/citations   → CitationManager（引用管理）
/projects/:id/quality     → QualityDashboard（质量监控）
/knowledge                → KnowledgeBase（知识库管理，增强版）
```

**关键变化**：

- 首页从表格变为仪表盘（`Dashboard` 替代 `ProjectList`）
- 工作台路由从 `/write?projectId=xxx` 改为 RESTful `/projects/:id`
- 新增引用管理和质量监控两个独立页面

### 11.7 实施优先级与依赖关系

```
Phase 1 — 基础框架 ✅ 已完成
├── ✅ 1.1 目录结构重组（api/stores/components/types/utils/hooks）
├── ✅ 1.2 TypeScript 类型定义（types/*.ts）
├── ✅ 1.3 API 层模块化拆分（api/*.ts，9 个模块）
├── ✅ 1.4 Zustand Store 骨架（6 个 Store：app/project/outline/autopilot/settings/quality）
├── ✅ 1.5 通用组件（EmptyState / LoadingSpinner / ErrorBoundary）
├── ✅ 1.6 路由结构调整（React Router config 更新，RESTful 风格）

Phase 2 — 侧边栏 + 首页 ✅ 已完成
├── ✅ 2.1 StatsSidebar 组件（数据概览 StatCard + 阶段分布 PhaseBar + 快捷操作 2×2 按钮组）
├── ✅ 2.2 AppLayout 主布局重构（Header 含主题/设置/帮助/关于工具栏 + Sider 折叠/展开）
├── ✅ 2.3 Dashboard 首页（项目卡片网格 + 搜索 + 新建项目模态框 + 批量操作）
├── ✅ 2.4 后端 GET /api/stats/overview 接口（handlers/project.rs — get_stats_overview）

Phase 3 — 写作工作台 ✅ 已完成
├── ✅ 3.1 三栏布局（大纲 Tree 280px + 编辑器 1fr + 日志/质量 240px）
├── ✅ 3.2 大纲树（Ant Design Tree + outlineToTreeData 转换 + 状态标签）
├── ✅ 3.3 SSE 自动驾驶日志流（EventSource + 实时 phase_change / section_progress 事件）
├── ✅ 3.4 质量侧栏（全文进度 + 字数统计）
└── ⏳ 3.5 Markdown 渲染（待启用 react-markdown + remark-gfm）

Phase 4 — 设置 + LLM 控制台 ✅ 已完成
├── ✅ 4.1 AppSettingsModal 框架（4 Tab + 注册表逻辑）
├── ✅ 4.2 AppearanceSection（主题/字号/侧边栏）
├── ✅ 4.3 WritingPrefsSection（字数/引用格式/密度/自动保存）
├── ✅ 4.4 AutopilotSection（重试/闸门/熔断/自动审阅）
├── ✅ 4.5 LLMEngineSection（多 Profile 管理 + 测试）
├── ✅ 4.6 LLMControlPanel Drawer（4 厂商预设/自定义/运行时状态）
├── ✅ 4.7 useAppStore 扩展（llmConsoleOpen 状态）
├── ✅ 4.8 侧边栏快捷操作集成（LLM 控制台按钮触发 Drawer）
├── ✅ 4.9 后端 GET/PUT /api/settings 接口（handlers/settings.rs）
├── ✅ 4.10 后端 GET/PUT /api/v1/llm/config 接口（handlers/llm.rs）

Phase 5 — 知识库 + 引用 + 质量 ✅ 已完成
├── ✅ 5.1 知识库批量操作（多选 + 批量删除 + 上传进度反馈）
├── ✅ 5.2 DocumentTable 增强（索引进度条 + 按文档索引标签 + 重试按钮）
├── ✅ 5.3 检索测试面板（混合检索 UI + Enter 快捷键）
├── ✅ 5.4 CitationManager 页面（引用列表 + 格式切换 + 详情预览）
├── ✅ 5.5 CitationPreview（格式化预览面板 + 复制 + 元数据卡片）
├── ✅ 5.6 QualityDashboard 页面（ECharts 四宫格 + 各节明细表）
├── ✅ 5.7 路由注册（/projects/:id/citations + /projects/:id/quality）
├── ✅ 5.8 后端对应接口对接验证（Phase C 全部路线已实现并编译通过）

Phase 6 — 打磨优化 ✅ 已完成
├── ✅ 6.1 键盘快捷键绑定（Ctrl+K 搜索 / Ctrl+N 首页 / Ctrl+, 设置 / Ctrl+Shift+L LLM / Esc 关闭弹窗）
├── ✅ 6.2 国际化 i18n 预留（I18nProvider + useI18n hook + zh-CN 词条 ~100 条）
├── ✅ 6.3 无障碍 a11y（aria-label 标注关键按钮）
├── ✅ 6.4 性能优化（EmptyState/LoadingSpinner/ErrorBoundary/StatsSidebar 加 React.memo）
├── ✅ 6.5 E2E 测试（Playwright 配置 + 8 条核心流程用例）
└── ✅ 6.6 移动端响应式布局基础（AppLayout 侧边栏折叠）
```

### 11.8 技术约束与注意事项

| 约束               | 说明                                                             |
| ------------------ | ---------------------------------------------------------------- |
| **UI 库**    | 必须使用 Ant Design 5（与现有技术栈一致），不可引入 Naive UI     |
| **图表库**   | ECharts 5（`echarts-for-react`），与 PlotPilot 保持一致        |
| **状态管理** | Zustand 4（轻量、简洁），不用 Redux                              |
| **Markdown** | `react-markdown` + `remark-gfm`，已在 package.json 声明      |
| **SSE**      | 原生 `EventSource` API，无需额外库                             |
| **文件上传** | Ant Design `Upload.Dragger` 组件 + `axios` FormData          |
| **路由**     | React Router 6（已在 package.json 声明）                         |
| **样式方案** | CSS Modules 或 Ant Design `style` 属性，避免 CSS-in-JS 冲突    |
| **构建**     | Vite 5（代码分割利用动态 `import()`）                          |
| **端口**     | 前端开发服务器 `localhost:3001`，代理到后端 `127.0.0.1:8006` |
| **后端依赖** | 部分前端功能需要后端先实现对应 API（标注在上方各节中）           |

---

## 十二、已知 Bug 排查报告（v1.2.1）

> **状态**：已定位根因，待修复 | **排查日期**：2026-05-28
>
> **问题来源**：用户反馈两个功能不可用 — ① 创建项目点击"创建"无反应 ② 知识库上传文件无反应、无显示

### 12.1 Bug #1：创建项目点击"创建"按钮无响应

#### 12.1.1 用户操作路径

```
首页（Dashboard） → 点击「+ 新建项目」按钮 → 弹出新建项目模态框
→ 填写：项目名称 / 学科领域 / 引用格式 / 目标字数 → 点击「创建」按钮
→ 【预期】模态框关闭，跳转到写作工作台 `/projects/:id`
→ 【实际】模态框不关闭，页面无任何变化，无错误提示
```

#### 12.1.2 完整调用链追踪

```
┌─ 前端 Dashboard.tsx ───────────────────────────────────────┐
│                                                            │
│  handleCreate() {                                          │
│    ① form.validateFields()     ✅ 通过（表单验证正常）       │
│    ② createProject({                                   │  │
│         title, citation_style, target_word_count,           │
│         discipline                                        │  │
│       })                                                 │  │
│  }                                                         │
│                                                            │
└──────────────────────┬─────────────────────────────────────┘
                       │ 调用 Zustand Store
                       ▼
┌─ stores/useProjectStore.ts ────────────────────────────────┐
│                                                            │
│  createProject: async (data) => {                           │
│    const project = await projectApi.createProject(data);   │ ③
│    set((s) => ({ projects: [project, ...s.projects] }));   │
│    return project;                                         │
│  }                                                         │
│                                                            │
└──────────────────────┬─────────────────────────────────────┘
                       │ 调用 API 模块
                       ▼
┌─ api/project.ts ───────────────────────────────────────────┐
│                                                            │
│  export async function createProject(data) {               │
│    const res = await api.post("/v1/projects", data);      │ ④ ❌
│    return res.data.data;                                   │
│  }                                                         │
│                                                            │
└──────────────────────┬─────────────────────────────────────┘
                       │ axios 发送 HTTP POST
                       │ baseURL = "/api"
                       │ 最终 URL = POST /api/v1/projects
                       ▼
┌─ Vite Dev Server (代理层) ─────────────────────────────────┐
│                                                            │
│  vite.config.ts proxy 配置:                                 │
│    '/api' → target: 'http://127.0.0.1:8006'               │
│                                                            │
│  代理转发: POST http://127.0.0.1:8006/api/v1/projects      │ ⑤
│                                                            │
└──────────────────────┬─────────────────────────────────────┘
                       │ 后端 Axum Router 匹配路由
                       ▼
┌─ 后端 lib.rs（路由注册表） ────────────────────────────────┐
│                                                            │
│  .route(                                                   │
│      "/api/projects",          ← 注册的路由                │
│      get(list_projects).post(create_project)               │
│  )                                                          │
│                                                            │
│  ⚠️ 后端只注册了 /api/projects                              │
│  ❌ 没有注册 /api/v1/projects                               │
│                                                            │
│  结果: Axum 返回 404 Not Found                              │ ⑥
│                                                            │
└────────────────────────────────────────────────────────────┘
                       │
                       ▼ 返回 404 给前端
┌─ 前端异常处理 ─────────────────────────────────────────────┐
│                                                            │
│  handleCreate 的 catch 块:                                  │
│    catch (e: any) {                                        │
│      if (e.errorFields) return;  ← 表单验证错误，静默        │
│      message.error("创建失败");    ← API 错误，应弹提示     │ ⑦
│    }                                                        │
│                                                            │
│  ⚠️ 但 axios 404 错误可能被浏览器/拦截器吞掉                 │
│     导致 message.error 未触发或一闪而过                      │
│     用户看到的就是"点了没反应"                               │
│                                                            │
└────────────────────────────────────────────────────────────┘
```

#### 12.1.3 根因分析

| 层级              | 问题                     | 详情                                                                                                                                   |
| ----------------- | ------------------------ | -------------------------------------------------------------------------------------------------------------------------------------- |
| **🔴 根因** | **API 路径不一致** | 前端 `api/post("/v1/projects")` → 实际发到 `POST /api/v1/projects`；后端只注册了 `POST /api/projects`。路径多了一个 `v1` 前缀 |
| **🟡 加剧** | 错误被吞                 | axios 404 异常在 catch 中处理不够明显，用户看不到 "创建失败" 提示                                                                      |
| **🟡 加剧** | 无 loading 状态          | 创建按钮点击后没有 loading 动画，用户无法判断是否在请求中                                                                              |

#### 12.1.4 数据流对比（前端发送 vs 后端期望）

```
前端实际发送的请求：
━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━
POST http://127.0.0.1:8006/api/v1/projects
Content-Type: application/json

{
  "title": "'1+4+N'模式：提升0-5岁乡村青年牧师专业素养的策略研究",
  "citation_style": "gb7714",
  "target_word_count": 8000,
  "discipline": "其他"
}
━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━

后端期望接收的请求：
━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━
POST http://127.0.0.1:8006/api/projects          ← 注意：无 v1 前缀！
Content-Type: application/json

{
  "title": "...",
  "citation_style": "gb7714",
  "target_word_count": 8000,
  "discipline": "其他"          ← 这个字段后端有定义但未使用
}
━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━

后端 CreateProjectRequest 结构体（models.rs）：
  - title: String              ✅ 前端有传
  - citation_style: String     ✅ 前端有传（默认 gb7714）
  - target_word_count: u32     ✅ 前端有传（默认 5000）
  - discipline: Option<String> ✅ 前端有传（但后端 create_project handler 未使用此字段）

后端 ProjectService.create_project 签名（project/mod.rs）：
  create_project(title, citation_style: CitationStyle, target_word_count: u32)
  → 注意：签名只有 3 个参数，discipline 字段被丢弃！
```

#### 12.1.5 影响范围

此路径不一致问题影响**所有项目相关 API 调用**：

| 前端 api/project.ts 函数 | 前端请求路径                                 | 后端注册路径                        | 是否匹配      |
| ------------------------ | -------------------------------------------- | ----------------------------------- | ------------- |
| `listProjects()`       | `GET /v1/projects`                         | `GET /api/projects`               | ❌ 多了 v1    |
| `createProject()`      | `POST /v1/projects`                        | `POST /api/projects`              | ❌ 多了 v1    |
| `getProject(id)`       | `GET /v1/projects/{id}`                    | `GET /api/projects/{id}`          | ❌ 多了 v1    |
| `updateProject(id)`    | `PUT /v1/projects/{id}`                    | ❌ 后端未注册 PUT                   | ❌ 路由不存在 |
| `deleteProject(id)`    | `DELETE /v1/projects/{id}`                 | `DELETE /api/projects/{id}`       | ❌ 多了 v1    |
| `getOutline(pid)`      | `GET /v1/projects/{pid}/outline`           | `GET /api/projects/{pid}/outline` | ❌ 多了 v1    |
| `updateOutline(pid)`   | `PUT /v1/projects/{pid}/outline`           | ❌ 后端未注册 PUT                   | ❌ 路由不存在 |
| `generateOutline(pid)` | `POST /v1/projects/{pid}/outline/generate` | ❌ 后端未注册                       | ❌ 路由不存在 |

---

### 12.2 Bug #2：知识库上传文件无反应、无显示

#### 12.2.1 用户操作路径

```
知识库页面（KnowledgeBase） → 看到 Dragger 拖拽上传区域
→ 选择文件或拖拽 PDF/Word/TXT 文件到虚线框内
→ 【预期】显示上传进度条 → 上传成功 → 文件出现在下方文档表格中
→ 【实际】拖拽区域无任何视觉反馈，文件列表始终为空，无错误提示
```

#### 12.2.2 完整调用链追踪

```
┌─ 前端 KnowledgeBase.tsx ──────────────────────────────────┐
│                                                            │
│  <Dragger                                                   │
│    multiple                                                 │
│    customRequest={handleUpload}    ← 自定义上传逻辑          │ ①
│    showUploadList={false}                                    │
│    accept=".pdf,.docx,.txt,.html,.htm,.md"                  │
│  >                                                           │
│                                                            │
│  handleUpload = async (options) => {                         │
│    const { file, onSuccess, onError } = options;            │
│    setUploading(true);                                       │
│    const doc = await knowledgeApi.uploadDocument(file);     │ ②
│    message.success(`${file.name} 上传成功`);                 │
│    loadDocs();                                              │
│  };                                                         │
│                                                            │
└──────────────────────┬─────────────────────────────────────┘
                       │ 调用 knowledge API
                       ▼
┌─ api/knowledge.ts ─────────────────────────────────────────┐
│                                                            │
│  export async function uploadDocument(file: File) {         │
│    const formData = new FormData();                         │
│    formData.append("file", file);                          │
│    const res = await api.post(                             │
│      "/v1/knowledge/upload",                               │ ③ ❌ 问题 A
│      formData,                                             │
│      { headers: { "Content-Type": "multipart/form-data" }} │ ④ ❌ 问题 B
│    );                                                       │
│    return res.data.data;                                    │
│  }                                                         │
│                                                            │
└──────────────────────┬─────────────────────────────────────┘
                       │ axios 发送 HTTP POST
                       │ 最终 URL = POST /api/v1/knowledge/upload
                       │ Content-Type = multipart/form-data
                       │ Body = FormData { file: <File对象> }
                       ▼
┌─ Vite Dev Server 代理转发 ─────────────────────────────────┤
│                                                            │
│  POST http://127.0.0.1:8006/api/v1/knowledge/upload        │ ⑤
│                                                            │
└──────────────────────┬─────────────────────────────────────┘
                       │ 后端 Axum Router 匹配
                       ▼
┌─ 后端 lib.rs（知识库路由注册） ────────────────────────────┐
│                                                            │
│  .route(                                                   │
│      "/api/knowledge/documents",                            │
│      get(list_documents).post(add_document)                │
│  )                                                          │
│  .route(                                                   │
│      "/api/knowledge/documents/{id}",                       │
│      delete(delete_document)                                │
│  )                                                          │
│                                                            │
│  ⚠️ 后端注册的路由：                                          │
│    GET  /api/knowledge/documents     ← 列表（这个能用）      │
│    POST /api/knowledge/documents     ← 添加文档             │
│    DELETE /api/knowledge/documents/:id ← 删除               │
│                                                            │
│  ❌ 后端完全没有：                                            │
│    POST /api/v1/knowledge/upload    ← 前端调用的路径不存在！  │ ⑥
│                                                            │
│  结果: Axum 返回 404 Not Found                              │
│                                                            │
└────────────────────────────────────────────────────────────┘
```

#### 12.2.3 根因分析（三层问题）

| 层级                | 问题                       | 严重程度 | 详情                                                                                                                                                                                              |
| ------------------- | -------------------------- | -------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| **🔴 问题 A** | **上传路径不存在**   | 致命     | 前端发到 `POST /api/v1/knowledge/upload`，后端根本没有这条路由                                                                                                                                  |
| **🔴 问题 B** | **协议完全不匹配**   | 致命     | 即使路径对了也不行 — 前端用 `multipart/form-data` 上传二进制 File 对象；后端 `add_document` 只接受 JSON body `{file_name, file_path, file_type, content}`，其中 `content` 是纯文本字符串 |
| **🟠 问题 C** | **缺少文件解析能力** | 架构缺陷 | 后端 KnowledgeService.add_document() 直接接收文本字符串做分块，没有任何 PDF/DOCX/HTML 解析器将二进制文件转为文本的能力                                                                            |

#### 12.2.4 数据流对比（前端发送 vs 后端期望）

```
前端实际发送的请求（Dragger customRequest 触发）：
━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━
POST http://127.0.0.1:8006/api/v1/knowledge/upload
Content-Type: multipart/form-data; boundary=----WebKitFormBoundary...

------WebKitFormBoundary...
Content-Disposition: form-data; name="file"; filename="论文.pdf"
Content-Type: application/pdf

<二进制 PDF 文件内容，可能是几 MB 的原始字节>
------WebKitFormBoundary...--
━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━

后端 add_document 期望接收的请求：
━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━
POST http://127.0.0.1:8006/api/knowledge/documents
Content-Type: application/json

{
  "file_name": "论文.pdf",
  "file_path": "data/knowledge/paper1.pdf",
  "file_type": "pdf",
  "content": "这是从PDF提取出来的纯文本内容..."
                    ^^^^^^^^^^^^^^^^^^^^^^^^^^^^
                    后端需要的是已经解析好的文本字符串，
                    不是二进制文件！
}
━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━

后端处理流程（knowledge/mod.rs add_document）：
  1. 接收 AddDocumentRequest { file_name, file_path, file_type, content }
  2. 创建 KnowledgeDocument 记录（写入 SQLite）
  3. split_into_chunks(content, 512) — 对 content 文本做分块
  4. 将每个 chunk 写入数据库
  5. 标记 indexed_at = now

⚠️ 整个流程假设 content 已经是可读文本！
   没有任何步骤负责：File(PDF) → 二进制读取 → 文本提取 → content
```

#### 12.2.5 知识库所有 API 路径对比

| 前端 api/knowledge.ts 函数 | 前端请求路径                            | 后端注册路径                             | 是否匹配   | 备注                    |
| -------------------------- | --------------------------------------- | ---------------------------------------- | ---------- | ----------------------- |
| `uploadDocument(file)`   | `POST /v1/knowledge/upload`           | ❌ 不存在                                | ❌         | 路径完全不同 + 协议不同 |
| `listDocuments()`        | `GET /v1/knowledge/documents`         | `GET /api/knowledge/documents`         | ❌ 多了 v1 |                         |
| `addDocument(data)`      | `POST /v1/knowledge/documents`        | `POST /api/knowledge/documents`        | ❌ 多了 v1 |                         |
| `deleteDocument(id)`     | `DELETE /v1/knowledge/documents/{id}` | `DELETE /api/knowledge/documents/{id}` | ❌ 多了 v1 |                         |
| `searchKnowledge(data)`  | `POST /v1/knowledge/search`           | ❌ 不存在                                | ❌         | 后端无检索接口          |

#### 12.2.6 架构缺陷分析：知识库文件上传缺失的完整链条

当前 PenGen 的知识库功能存在一个**架构断层**：

```
                        ┌─ 现状（断裂）────────────────────────────┐
                        │                                        │
  用户拖入 PDF ──────►  前端 Dragger 收到 File 对象              │
       │                 │                                      │
       │                 ▼                                      │
       │           前端直接 POST multipart/form-data            │
       │           （包含原始二进制文件）                         │
       │                 │                                      │
       │                 ▼                                      │
       │           后端 ???                                     │
       │           （无路由 / 无处理器 / 无解析器）               │
       │                 │                                      │
       │                 ✗ 断裂！                                │
       │                                                        │
       ▼                                                        │
  应有的完整链条：                                               │
                                                                │
  用户拖入 PDF ──► 前端 Dragger 收到 File 对象                   │
       │              │                                         │
       │              ▼                                         │
       │        前端 POST multipart/form-data 到后端             │
       │              │                                         │
       │              ▼                                         │
       │        后端 Upload Handler 接收 Multipart               │
       │              │                                         │
       │              ├─ 根据 file_type 选择解析器                │
       │              │   ├─ PDF  → lopdf 提取文本               │
       │              │   ├─ DOCX → quick-xml 解析 DOCX XML     │
       │              │   ├─ HTML → scraper 提取正文             │
       │              │   └─ TXT/MD → 直接读取                   │
       │              │                                         │
       │              ▼                                         │
       │        得到 extracted_text: String                      │
       │              │                                         │
       │              ▼                                         │
       │        调用 KnowledgeService.add_document(              │
       │          file_name, file_path, file_type,              │
       │          content=extracted_text                        │
       │        )                                               │
       │              │                                         │
       │              ▼                                         │
       │        分块 → 入库 → 返回 DocumentResponse              │
       │                                                        │
       └────────────────────────────────────────────────────────┘
```

#### 12.2.7 后端已有的依赖 vs 缺失的实现

Cargo.toml 中已声明的依赖（可用于文件解析）：

| Crate                               | 版本   | 用途                | 当前是否使用             |
| ----------------------------------- | ------ | ------------------- | ------------------------ |
| `lopdf`                           | 已声明 | PDF 文本提取        | ❌ 未接入 upload handler |
| `quick-xml`                       | 已声明 | DOCX XML 解析       | ❌ 未接入 upload handler |
| `scraper`                         | 已声明 | HTML 正文提取       | ❌ 未接入 upload handler |
| `axum-extra` (extract::Multipart) | 需确认 | 接收 multipart 表单 | ❌ 未引入                |

**关键发现**：项目 Cargo.toml 中已经包含了 PDF/DOCX/HTML 解析所需的全部 crate 依赖，但**从未在 handler 层接入过文件上传和解析流程**。这些依赖目前是"死代码"。

---

### 12.3 综合整改方案

#### 12.3.1 问题分类总览

| Bug ID        | 现象                   | 根因类型                               | 影响模块                     | 修复优先级              |
| ------------- | ---------------------- | -------------------------------------- | ---------------------------- | ----------------------- |
| **#1**  | 创建项目点击无反应     | 前后端 API 路径不一致（v1 前缀多余）   | api/project.ts + lib.rs 路由 | 🔴 P0 — 阻断核心流程   |
| **#2A** | 上传文件无反应         | 上传路由不存在（/v1/knowledge/upload） | api/knowledge.ts + lib.rs    | 🔴 P0 — 功能完全不可用 |
| **#2B** | 即使路由通了也无法工作 | 协议 mismatch（multipart vs JSON）     | handlers/knowledge.rs        | 🔴 P0 — 数据格式不对   |
| **#2C** | 无法真正上传 PDF/DOCX  | 缺少文件解析 handler                   | 需新增 handlers/upload.rs    | 🟠 P1 — 架构补全       |

#### 12.3.2 修复策略

**策略选择：统一为后端路由规范（去掉前端的 v1 前缀）**

理由：

- 后端现有路由均不带 `v1` 前缀（`/api/projects`, `/api/knowledge/documents` 等）
- 只有 LLM 相关的新接口用了 `/api/v1/llm/*`（因为那是后来加的）
- 最小改动量方案：统一前端 API 路径，去掉多余的 `v1` 前缀

**具体改动清单**：

##### 改动 1：统一前端 API 路径（去掉 v1 前缀）

涉及文件：`frontend/src/api/project.ts`、`frontend/src/api/knowledge.ts`、`frontend/src/api/writing.ts` 等

```typescript
// 改前
api.get("/v1/projects")
api.post("/v1/projects", data)
api.get("/v1/knowledge/documents")
api.post("/v1/knowledge/upload")

// 改后
api.get("/projects")
api.post("/projects", data)
api.get("/knowledge/documents")
api.post("/knowledge/upload")  // 或改为 documents（见下文）
```

##### 改动 2：后端新增文件上传路由与 Handler

需要在 `lib.rs` 新增路由，并创建新的 handler 处理 multipart 文件上传 + 格式解析：

```
新增路由：
  POST /api/knowledge/upload    — 接收 multipart 文件，自动解析文本，再调 add_document

新增/修改文件：
  pengen-server/src/handlers/upload.rs   — 文件上传 Handler（Multipart 接收 + 文件类型判断 + 解析分发）
  pengen-server/src/lib.rs                — 注册新路由
  pengen-application/src/knowledge/mod.rs — 新增 extract_text_from_bytes 方法
```

##### 改动 3：知识库 upload API 路径决策

两种可选方案：

| 方案                | 上传路径                               | 说明                                                                                  |
| ------------------- | -------------------------------------- | ------------------------------------------------------------------------------------- |
| **A（推荐）** | `POST /api/knowledge/upload`         | 新增专用上传接口，内部完成：接收文件 → 解析文本 → 调 add_document                   |
| B                   | 复用 `POST /api/knowledge/documents` | 让同一个接口同时支持 JSON（手动录入）和 multipart（文件上传），通过 Content-Type 分流 |

推荐方案 A，职责更清晰。

##### 改动 4：前端 Dragger 上传对接新接口

修改 `frontend/src/api/knowledge.ts` 的 `uploadDocument` 函数：

```typescript
// 改后：路径对齐后端新接口
export async function uploadDocument(file: File): Promise<DocumentItem> {
  const formData = new FormData();
  formData.append("file", file);
  const res = await api.post("/knowledge/upload", formData, {
    headers: { "Content-Type": "multipart/form-data" },
    timeout: 120000,  // 大文件需要更长超时
  });
  return res.data.data;
}
```

#### 12.3.3 后端文件上传 Handler 设计（待实现）

```rust
// handlers/upload.rs — 伪代码设计

/// POST /api/knowledge/upload
/// 接收 multipart/form-data，自动根据文件扩展名选择解析器
pub async fn upload_document(
    State(state): State<AppState>,
    mut multipart: Multipart,
) -> Json<ApiResponse<DocumentResponse>> {
  
    // 1. 从 multipart 中提取 file 字段
    let field = multipart.next_field().await?;
    let original_filename = field.file_name().unwrap_or("unknown").to_string();
    let raw_bytes = field.bytes().await?;
  
    // 2. 根据扩展名判断文件类型
    let extension = original_filename
        .rsplit('.').next().unwrap_or("")
        .to_lowercase();
  
    let file_type = match extension.as_str() {
        "pdf" => FileType::Pdf,
        "docx" => FileType::Docx,
        "html" | "htm" => FileType::Html,
        "md" => FileType::Markdown,
        _ => FileType::Txt,
    };
  
    // 3. 根据文件类型选择解析器，提取纯文本
    let content = match file_type {
        FileType::Pdf => extract_pdf_text(&raw_bytes)?,
        FileType::Docx => extract_docx_text(&raw_bytes)?,
        FileType::Html => extract_html_text(&raw_bytes)?,
        _ => String::from_utf8_lossy(&raw_bytes).to_string(),
    };
  
    if content.trim().is_empty() {
        return Json(ApiResponse::error("文件内容为空或无法解析"));
    }
  
    // 4. 生成存储路径
    let file_path = format!("data/knowledge/{}", sanitize_filename(&original_filename));
  
    // 5. 调用已有 KnowledgeService.add_document()
    let doc = state.knowledge_service
        .add_document(original_filename, file_path, file_type, content, Default::default())
        .await?;
  
    Json(ApiResponse::ok(DocumentResponse::from(doc)))
}

// 文本提取函数（利用已有的 lopdf / quick-xml / scraper crate）
fn extract_pdf_text(bytes: &[u8]) -> anyhow::Result<String> { /* lopdf */ }
fn extract_docx_text(bytes: &[u8]) -> anyhow::Result<String> { /* quick-xml */ }
fn extract_html_text(bytes: &[u8]) -> anyhow::Result<String> { /* scraper */ }
```

#### 12.3.4 完整修复依赖关系图

```
Phase A — 路径统一（立即修复 #1 和部分 #2）
├── A1. frontend/src/api/project.ts        — 6 处 /v1/ → /
├── A2. frontend/src/api/knowledge.ts      — 5 处 /v1/ → /
├── A3. frontend/src/api/writing.ts        — N 处 /v1/ → /
├── A4. frontend/src/api/citation.ts       — N 处 /v1/ → /
├── A5. frontend/src/api/autopilot.ts      — N 处 /v1/ → /
├── A6. frontend/src/api/quality.ts        — N 处 /v1/ → /
└── A7. 验证：创建项目功能恢复 ✅

Phase B — 文件上传能力（修复 #2 完整链路）
├── B1. pengen-server/Cargo.toml           — 确认 axum-extra 在 dependencies
├── B2. pengen-server/src/handlers/upload.rs — 新建：Multipart 接收 + 文件解析
├── B3. pengen-server/src/lib.rs           — 注册 POST /api/knowledge/upload
├── B4. pengen-application/src/knowledge/mod.rs — 新增 extract_text_from_bytes()
├── B5. frontend/src/api/knowledge.ts      — uploadDocument 路径改为 /knowledge/upload
└── B6. 验证：PDF/DOCX/TXT 上传 → 解析 → 分块 → 显示在列表 ✅

Phase C — 补全缺失的后端路由 ✅ 已完成（2026-05-28）
├── ✅ C1. PUT /api/projects/{id}                         — updateProject 处理器 + 路由
├── ✅ C2. POST /api/projects/{id}/outline/generate       — generateOutline 处理器 + 路由
├── ✅ C2. PUT /api/projects/{id}/outline                 — updateOutline 处理器 + OutlineService::replace_outline
├── ✅ C3. GET /api/projects/{id}/sections/{sid}          — getSection 处理器 + WritingService::get_section
├── ✅ C3. POST /api/projects/{id}/sections/{sid}/write   — writeSection 处理器 + WritingService::write_section
├── ✅ C3. GET /api/projects/{id}/citations               — getCitations 处理器
├── ✅ C3. PUT /api/projects/{id}/citations/style          — updateCitationStyle 处理器
├── ✅ C4. POST /api/knowledge/search                     — searchDocuments 处理器
├── ✅ C4. GET /api/settings                               — getSettings 处理器 + handlers/settings.rs
├── ✅ C4. PUT /api/settings                               — updateSettings 处理器
├── ✅ C4. GET /api/projects/{id}/quality/report           — getQualityReport 处理器 + QualityReport Serialize
├── ✅ C5. 全部编译通过，前后端路由一致性验证通过 ✅
```

---

### 12.4 风险评估与注意事项

| 风险项       | 说明                                             | 缓解措施                                     |
| ------------ | ------------------------------------------------ | -------------------------------------------- |
| PDF 解析质量 | `lopdf` 对扫描版 PDF / 图片型 PDF 无法提取文本 | 前端增加提示："仅支持文本型 PDF"             |
| 大文件超时   | PDF 可能几十 MB，默认 30s 超时不够               | 前端上传请求设 `timeout: 120000`           |
| 并发上传     | 同时上传多个文件可能导致资源竞争                 | 后端用 tokio::spawn 异步处理，前端限制并发数 |
| 存储路径     | `data/knowledge/` 目录需确保存在且可写         | 后端启动时检查并创建目录                     |
| 文件名安全   | 用户上传的文件名可能含 `../` 等路径穿越字符    | 使用 `sanitize_filename()` 过滤            |

## 十三、v1.2.2 更新日志（2026-05-28）

### Phase C 后端路由补全

**问题回顾**：Phase 1-3 前端改造完成后，大量前端 API 调用因后端路由缺失而无法生效（updateProject / updateOutline / generateOutline / searchKnowledge 等）。

**整改内容**：

| 模块     | 新增路由                                                   | 方法    | 文件                                                 |
| -------- | ---------------------------------------------------------- | ------- | ---------------------------------------------------- |
| 项目管理 | `/api/projects/{id}`                                     | PUT     | `handlers/project.rs` — `update_project`        |
| 大纲     | `/api/projects/{project_id}/outline/generate`            | POST    | `handlers/writing.rs` — `generate_outline`      |
| 大纲     | `/api/projects/{project_id}/outline`                     | PUT     | `handlers/writing.rs` — `update_outline`        |
| 章节     | `/api/projects/{project_id}/sections/{section_id}`       | GET     | `handlers/writing.rs` — `get_section`           |
| 章节     | `/api/projects/{project_id}/sections/{section_id}/write` | POST    | `handlers/writing.rs` — `write_section`         |
| 引用     | `/api/projects/{project_id}/citations`                   | GET     | `handlers/writing.rs` — `get_citations`         |
| 引用     | `/api/projects/{project_id}/citations/style`             | PUT     | `handlers/writing.rs` — `update_citation_style` |
| 知识库   | `/api/knowledge/search`                                  | POST    | `handlers/knowledge.rs` — `search_documents`    |
| 设置     | `/api/settings`                                          | GET/PUT | `handlers/settings.rs` — 新建模块                 |
| 质量     | `/api/projects/{project_id}/quality/report`              | GET     | `handlers/writing.rs` — `get_quality_report`    |

**应用层新增方法**：

- `OutlineService::replace_outline` — 整体替换大纲（先删后建）
- `WritingService::get_section` — 获取单个章节
- `WritingService::write_section` — 触发 LLM 章节生成并保存
- `AutopilotService::pause_session` — 暂停自动驾驶
- `AutopilotService::resume_session` — 恢复自动驾驶
- `AutopilotService::find_session` — 查询自动驾驶会话

**依赖变更**：

- `pengen-server/Cargo.toml`：新增 `chrono`（workspace 已有）
- `QualityReport`：新增 `serde::Serialize` derive

## 十四、v1.2.3 Bug 分析与整改方案（2026-05-28）

### Bug 1：新建项目 → 点击「创建」按钮没反应

> **实际验证**：`POST /api/projects` 返回 422 错误：
> `target_word_count: invalid type: string "8000", expected u32`

#### 根因链

```
前端 Dashboard.tsx
  <Input type="number" />  → Ant Design 返回字符串 "8000"
      ↓
  handleCreate() 中 target_word_count: values.target_word_count || 8000
      ↓  ("8000" 是真值，不会被 || 替换)
  JSON.stringify → {"target_word_count": "8000"}
      ↓
  axios POST /api/projects
      ↓
后端 models.rs — CreateProjectRequest
  pub target_word_count: u32
      ↓ serde_json 反序列化失败：string → u32
返回 422 Unprocessable Entity
      ↓
前端 handleCreate catch 块
  if (e.errorFields) return;  ← axios 错误没有 .errorFields
  message.error("创建失败");   ← 理论上应显示，但经验证用户看不到
```

**关键矛盾**：`message.error("创建失败")` 理论上应可见，但用户说"没反应"。可能原因：

- Modal 的 `onOk` 在 Ant Design 5 中处理 async 函数时，如果返回 rejected promise，Modal 不会关闭也不会触发按钮的 feedback
- 需要检查浏览器 Console 中是否有 422 网络错误日志

#### 修复方案（4 条）

| 编号 | 位置                        | 问题                                         | 修复                                                    |
| ---- | --------------------------- | -------------------------------------------- | ------------------------------------------------------- |
| B1-1 | `Dashboard.tsx` L213      | `<Input type="number">` 返回字符串         | 改为 `<InputNumber>` 组件，返回值是 number            |
| B1-2 | `Dashboard.tsx` L70-73    | `target_word_count` 无类型转换             | 添加 `parseInt(values.target_word_count, 10) \|\| 8000` |
| B1-3 | `Dashboard.tsx` L39-49    | `DISCIPLINES` 缺少「教育学」「教育管理学」 | 追加这两个学科到数组中                                  |
| B1-4 | `project.rs` handler L111 | `create_project` 不传 `discipline`       | Service 层新增参数或在 handler 中创建后 update          |

#### 架构缺陷：后端 discipline 不持久化

```
CreateProjectRequest 有 discipline: Option<String>
    ↓
create_project handler (line 111)
    state.project_service.create_project(req.title, citation_style, req.target_word_count)
    ↑ 没有 req.discipline！
    ↓
ProjectService::create_project (project/mod.rs L20)
    pub async fn create_project(title, citation_style, target_word_count)
    ↑ 签名没有 discipline 参数
    ↓
Project::new(title, citation_style, target_word_count)
    discipline: None        ← 始终为空
```

需要修改整个调用链：handler → service → entity constructor。

### Bug 2：知识库上传 → 选择文件后没反应

#### 根因分析

**根因 A：前端 API 层未校验 `res.data.success`**

```typescript
// api/knowledge.ts L6-10
export async function uploadDocument(file: File): Promise<DocumentItem> {
  const formData = new FormData();
  formData.append("file", file);
  const res = await api.post("/knowledge/upload", formData, { ... });
  return res.data.data;  // ← 不检查 res.data.success！
}
```

后端 `upload_document` 在遇到非 TXT/MD 文件时返回：

```json
{ "success": false, "data": null, "message": "暂不支持 PDF 格式上传..." }
```

HTTP 状态码是 **200**（不是 4xx/5xx），所以 `axios` 不视为错误 → `catch` 不触发 → `message.error` 不显示。但 `res.data.data` 是 `null`，`handleUpload` 中：

```typescript
try {
  const doc = await knowledgeApi.uploadDocument(file); // doc = null
  message.success("上传成功");                        // ← 显示成功但实际失败！
  onSuccess?.(doc);
  loadDocs();                                         // 刷新列表但不含该文件
} catch { ... }
```

**根因 B：`showUploadList={false}` 导致无视觉反馈**

Dragger 设置了 `showUploadList={false}`，即使 `onSuccess` 被调用，也不显示文件列表。唯一的反馈来源是 `message.success`/`message.error`。

**根因 C：`api/index.ts` 缺少 Axios 响应拦截器**

```typescript
const api = axios.create({ baseURL: "/api", timeout: 30000 });
// 没有 response interceptor！
```

所有后端返回的 `{ success: false }` 都被当作正常 HTTP 响应处理，不会进入 catch。

#### 修复方案（3 条）

| 编号 | 位置                       | 问题                       | 修复                                                                 |
| ---- | -------------------------- | -------------------------- | -------------------------------------------------------------------- |
| B2-1 | `api/knowledge.ts` L8-10 | 不检查 `success` 字段    | `if (!res.data.success) throw new Error(res.data.message)`         |
| B2-2 | `api/index.ts`           | 缺响应拦截器               | 添加 `axios.interceptors.response.use` 统一拦截 `success: false` |
| B2-3 | `KnowledgeBase.tsx` L330 | `showUploadList={false}` | 暂改为 `true`，显示上传文件卡片；完成后恢复                        |

> **修复状态**：全部 7 项已于 2026-05-28 完成。`cargo build` 通过，API 端点测试通过。前端无 TypeScript 诊断错误。

### v1.2.3 改动清单

| 文件                                      | 改动类型    | 内容                                                          |
| ----------------------------------------- | ----------- | ------------------------------------------------------------- |
| `frontend/src/pages/Dashboard.tsx`      | 修复 + 新增 | `Input`→`InputNumber`；DISCIPLINES 追加教育学/教育管理学 |
| `frontend/src/api/index.ts`             | 重建        | 添加 axios 响应拦截器（自动拦截 `success: false`）          |
| `frontend/src/pages/KnowledgeBase.tsx`  | 优化        | 移除重复 error toast，交由拦截器统一处理                      |
| `frontend/src/api/knowledge.ts`         | 防御        | 上传前检查 `res.data.success`                               |
| `pengen-domain/src/project/entities.rs` | 增强        | `Project::new` 新增 `discipline` 参数                     |
| `pengen-application/src/project/mod.rs` | 增强        | `ProjectService::create_project` 新增 `discipline` 参数   |
| `pengen-server/src/models.rs`           | 增强        | `ProjectResponse` 新增 `discipline` 字段                  |
| `pengen-server/src/handlers/project.rs` | 增强        | 5 处 `ProjectResponse` 构造添加 discipline + handler 传递   |

### 整改执行计划

```
B1-1: Dashboard <Input> → <InputNumber>         ← 高优先级，阻塞创建
B1-2: 添加 parseInt 消费转换                      ← 防御性，与 B1-1 互补
B1-3: DISCIPLINES 追加学科                       ← 高优先级，用户直接需求
B1-4: 后端 discipline 持久化                       ← 中优先级，数据完整性
B2-1: uploadDocument 添加 success 校验            ← 高优先级，上传反馈
B2-2: api/index.ts 添加响应拦截器                 ← 高优先级，全局影响
B2-3: showUploadList=true                     ← 中优先级，UX 改善
```

## 十五、v1.2.3 三大 Bug 分析与整改方案（2026-05-28）

### 概览

| Bug 编号 | 现象                                         | 严重程度         |
| -------- | -------------------------------------------- | ---------------- |
| Bug 3    | 项目创建后点击「生成大纲」失败               | 🔴 阻塞核心功能  |
| Bug 4    | 知识库只能添加 TXT，PDF/DOCX 等添加不进去    | 🟡 功能受限      |
| Bug 5    | 重进项目时 LLM 配置被重置（deepseek → gpt） | 🔴 阻断 LLM 调用 |

---

### Bug 3：生成大纲失败

#### 调用链路

```
前端 WritingWorkbench.tsx L180 handleGenerateOutline()
  → useOutlineStore.generateOutline(projectId)
  → projectApi.generateOutline(projectId)                    [api/project.ts:L38]
  → POST /api/projects/{id}/outline/generate
  → handlers::writing::generate_outline()                     [handlers/writing.rs:L231]
  → OutlineService::generate_outline()                       [outline/mod.rs:L27]
  → self.llm.generate(request)                               ← 🔴 关键调用
```

#### 根因：LLM 配置"双轨制"

系统存在**两套完全隔离的 LLM 配置体系**：

**轨道 A — 应用服务层**（`state.rs` L42-L47）：

```rust
let api_key = std::env::var("ARK_API_KEY")
    .unwrap_or_else(|_| "sk-xxx".to_string());
let llm = Arc::new(OpenAiAdapter::new(api_key, base_url, ...));

let outline_service = Arc::new(OutlineService::new(project_repo.clone(), llm.clone()));  // ← 用这个
let writing_service  = Arc::new(WritingService::new(project_repo.clone(), llm.clone())); // ← 也用这个
let quality_service  = Arc::new(QualityService::new(llm.clone()));                       // ← 也用这个
```

`OutlineService`、`WritingService`、`QualityService` 全部使用启动时创建的 **同一个** `OpenAiAdapter`。它在应用启动时一次性绑定 env var，之后**不可变更**。

**轨道 B — 前端 LLM 控制台**（`handlers/llm.rs` L11）：

```rust
static LLM_CONFIG: Mutex<Option<LLMConfigRequest>> = Mutex::new(None);
```

用户在前端 LLM 控制台配置的 DeepSeek 档案，通过 `PUT /api/v1/llm/config` 存入这个**内存静态 Mutex**，仅用于 `GET /api/v1/llm/config`（前端展示）和 `POST /api/v1/llm/test`（连接测试）。

**结论：两条轨道永不交汇。**

|              | 轨道 A（服务层）                                 | 轨道 B（LLM 控制台）            |
| ------------ | ------------------------------------------------ | ------------------------------- |
| 创建时机     | 服务器启动时                                     | 用户前端操作                    |
| 存储位置     | `state.rs` 局部变量                            | `handlers/llm.rs` 静态 Mutex  |
| 使用者       | OutlineService / WritingService / QualityService | 前端展示 + 测试                 |
| 可否动态切换 | ❌ 不可                                          | ✅ 可（但无实际用途）           |
| 重启后保留   | ❌ 否（回退到 env）                              | ❌ 否（回退到 env_llm_profile） |

**为什么生成大纲失败？** 因为轨道 A 的 `OpenAiAdapter` 使用 `"sk-xxx"` 占位符 API Key，调用 OpenAI / DeepSeek API 必然返回 `401 Unauthorized`。

#### 影响范围

**所有依赖 LLM 的功能全部故障**，包括：

- 🚫 生成大纲（`OutlineService::generate_outline`）
- 🚫 章节写作（`WritingService::write_section`）
- 🚫 质量审阅（`QualityService::review_section`）
- 🚫 自动驾驶全部阶段（`AutopilotService` 依赖以上三项）
- 🚫 RAG 向量化（`KnowledgeService` 依赖 `LlmService::embed`）

#### 整改方案

| 编号 | 方案                      | 文件                               | 描述                                                                                                     |
| ---- | ------------------------- | ---------------------------------- | -------------------------------------------------------------------------------------------------------- |
| B3-1 | LLM 配置持久化            | `handlers/llm.rs`                | 将 `LLM_CONFIG` 从静态 Mutex 迁移到 SQLite 持久化存储                                                  |
| B3-2 | 服务层读取持久化配置      | `state.rs`                       | `init_services()` 启动时从 DB 加载 LLM 配置，优先使用用户保存的档案                                    |
| B3-3 | 运行时热切换              | `state.rs` + `handlers/llm.rs` | `save_llm_config` 时更新全局 LLM 适配器（`Arc<dyn LlmService>`），使 OutlineService 等立即使用新配置 |
| B3-4 | LLM_PRESETS 补充 DeepSeek | `types/llm.ts`                   | 添加 DeepSeek 厂商预设（`deepseek-v4-pro` / `deepseek-chat`）                                        |

---

### Bug 4：知识库其他文件添加不进去

#### 调用链路

```
前端 KnowledgeBase.tsx L94 handleUpload()
  → knowledgeApi.uploadDocument(file)
  → POST /api/knowledge/upload (multipart/form-data)
  → handlers::knowledge::upload_document()                   [knowledge.rs:L83]
  → FileType::from_extension(ext)                            [value_objects.rs:L14]
  → match file_type { Txt => 处理, _ => 返回 error }        [knowledge.rs:L117-L130]
```

#### 根因：后端仅支持 TXT，前端却声称支持全格式

**后端** `upload_document` 的处理逻辑（`knowledge.rs:L114-L130`）：

```rust
match &file_type {
    FileType::Txt => {
        // 处理文本内容 → 存入数据库 ✅
        String::from_utf8(bytes.to_vec())...
    }
    _ => {
        // PDF / DOCX / HTML → 直接拒绝 ❌
        return Json(ApiResponse {
            success: false,
            message: "暂不支持 Pdf 格式上传（仅支持 TXT/MD）"
        });
    }
}
```

**前端** Dragger 组件（`KnowledgeBase.tsx:L314-L317`）：

```tsx
<Dragger
    accept=".pdf,.docx,.txt,.html,.htm,.md"   ← 声称支持 6 种格式
>
    <p>支持 PDF、Word (DOCX)、HTML、纯文本 (TXT)、Markdown</p>  ← 误导
</Dragger>
```

**实际支持矩阵**：

| 格式           | 前端 accept | 后端 from_extension       | upload_document 处理 | 结果     |
| -------------- | ----------- | ------------------------- | -------------------- | -------- |
| `.txt`       | ✅          | →`FileType::Txt`       | 文本处理 ✅          | 成功     |
| `.md`        | ✅          | →`FileType::Txt`       | 文本处理 ✅          | 成功     |
| `.pdf`       | ✅          | →`FileType::Pdf`       | 走 `_` 分支 ❌     | 拒绝     |
| `.docx`      | ✅          | →`FileType::Docx`      | 走 `_` 分支 ❌     | 拒绝     |
| `.html/.htm` | ✅          | →`FileType::Html`      | 走 `_` 分支 ❌     | 拒绝     |
| 其他           | ❌          | →`None → Txt`（兜底） | 文本处理 ✅          | 意外成功 |

虽然 v1.2.3 的响应拦截器会弹出 `message.error` 提示错误，但用户期望的是"PDF 也能上传"。

#### 整改方案

**短期（推荐）**：修改前端 Dragger 和提示文案，如实告知仅支持 TXT/MD。

| 编号 | 方案                                                      | 文件                       |
| ---- | --------------------------------------------------------- | -------------------------- |
| B4-1 | `accept` 改为 `.txt,.md`                              | `KnowledgeBase.tsx` L316 |
| B4-2 | 提示文案改为"支持 TXT、Markdown（PDF/DOCX 解析即将上线）" | `KnowledgeBase.tsx` L322 |

**中期**：接入 PDF/DOCX 解析库。

| 编号 | 方案                                                 | 文件                                    |
| ---- | ---------------------------------------------------- | --------------------------------------- |
| B4-3 | 添加 `pdf_extract` / `lopdf` Rust crate 解析 PDF | `Cargo.toml` + 新增 `parsers/` 模块 |
| B4-4 | 添加 `docx-rs` / `docx` crate 解析 DOCX          | 同上                                    |
| B4-5 | 后端 upload_document 支持 Pdf/Docx/Html 分支         | `handlers/knowledge.rs`               |

---

### Bug 5：LLM 配置被重置（deepseek → gpt）

#### 触发场景

1. 用户打开 LLM 控制台 → 添加 DeepSeek 配置档案（provider=deepseek, model=deepseek-v4-pro, api_key=xxx）
2. `saveLLMConfig()` → `PUT /api/v1/llm/config` → 写入 `LLM_CONFIG` Mutex ← **纯内存**
3. 用户退出应用 / 服务器重启（如 cargo run 重编译）
4. 再次进入项目 → `getLLMConfig()` → `GET /api/v1/llm/config`
5. `LLM_CONFIG` Mutex 为 `None` → 降级到 `env_llm_profile()`
6. `env_llm_profile()` 硬编码返回 `provider: "openai"`, `model: "gpt-4o"`

#### 根因：零持久化的 LLM 配置

**后端** `handlers/llm.rs` L11：

```rust
static LLM_CONFIG: Mutex<Option<LLMConfigRequest>> = Mutex::new(None);
```

- ⚡ `save_llm_config` → `*guard = Some(req)` — 仅写入进程内存
- 🔄 服务器重启 → Mutex 归零 → `get_llm_config` 返回 `env_llm_profile()`
- 📦 `env_llm_profile()` 返回的 provider 永远是 `"openai"`，model 永远是 `"gpt-4o"`

**前端** `types/llm.ts` L37-L69 `LLM_PRESETS`：

```typescript
export const LLM_PRESETS: LLMPreset[] = [
  { key: 'openai', ... },
  { key: 'anthropic', ... },
  { key: 'doubao', ... },
  { key: 'custom', ... },
  // ❌ 没有 DeepSeek 预设！
];
```

这意味着用户要么通过"自定义"手动录入 DeepSeek，要么无法使用 DeepSeek。而手动录入的配置又在服务器重启后丢失。

#### 全链路逻辑

```
启动时:
  state.rs::init_services()
    → env::var("ARK_API_KEY") / env::var("OPENAI_API_KEY")
    → OpenAiAdapter::new(api_key, base_url, "text-embedding-3-small")  ← 轨道 A
    → OutlineService / WritingService / QualityService 全部使用此适配器

  handlers::llm::get_llm_config()
    → LLM_CONFIG.lock() → None（首次启动）
    → env_llm_profile() → provider="openai", model="gpt-4o"          ← 轨道 B 默认值

用户保存 DeepSeek:
  handlers::llm::save_llm_config()
    → LLM_CONFIG.lock() → Some({ profiles: [..., { deepseek }], ... }) ← 仅内存

服务器重启:
  LLM_CONFIG → None                                                    ← 全部丢失
  get_llm_config() → env_llm_profile() → openai/gpt-4o                 ← 回到默认
  OutlineService 仍用 env 的 OpenAiAdapter（sk-xxx）                      ← 从未变过
```

#### 影响范围

- 🔴 用户配置的 LLM 档案在服务器重启后丢失
- 🔴 默认回退到 openai/gpt-4o，用户需重新手动配置 DeepSeek
- 🔴 即使用户正确配置了 LLM，`OutlineService` 等也不会使用它（轨道 A/B 隔离）
- 🟡 LLM_PRESETS 缺 DeepSeek 选项，用户体验差

#### 整改方案

| 编号 | 方案                           | 文件                | 描述                                                                                                                             |
| ---- | ------------------------------ | ------------------- | -------------------------------------------------------------------------------------------------------------------------------- |
| B5-1 | LLM 配置 SQLite 持久化         | `handlers/llm.rs` | 替换 `static Mutex` 为 `SqliteLlmConfigRepo`，读写 `llm_config` 表                                                         |
| B5-2 | 启动时加载持久化配置           | `state.rs`        | `init_services()` 优先从 DB 读取 LLM 配置创建适配器                                                                            |
| B5-3 | `env_llm_profile()` 仅作兜底 | `handlers/llm.rs` | 仅在 DB 中无配置时使用环境变量；DB 中有配置则用 DB                                                                               |
| B5-4 | `LLM_PRESETS` 添加 DeepSeek  | `types/llm.ts`    | 添加 `{ key: 'deepseek', label: 'DeepSeek', default_model: 'deepseek-chat', default_base_url: 'https://api.deepseek.com/v1' }` |

---

### 架构缺陷总结

三个 Bug 共享同一个根因：**LLM 配置系统存在"双轨制"架构缺陷**。

```
                     ┌─────────────────────────────────┐
                     │        LLM 配置系统现状           │
                     │                                  │
  ┌──────────────┐   │   ┌──────────────────────────┐  │
  │ 环境变量      │───▶───│  OpenAiAdapter (轨道 A)    │  │
  │ ARK_API_KEY  │   │   │  state.rs 启动时创建       │  │
  │ OPENAI_API_KEY│  │   │  供 Outline/Writing/       │  │
  └──────────────┘   │   │  Quality 服务使用          │  │
                     │   └──────────────────────────┘  │
  ┌──────────────┐   │                                  │
  │ 前端 LLM 控制台│──▶───│  LLM_CONFIG Mutex (轨道 B)   │  │
  │ DeepSeek 配置  │   │   handlers/llm.rs 内存存储     │  │
  └──────────────┘   │   仅用于展示和测试               │  │
                     │   重启即丢失 ✗                   │  │
                     └─────────────────────────────────┘
```

**整改目标架构**：

```
  ┌──────────────┐
  │ 前端 LLM 控制台│──▶── PUT /api/v1/llm/config
  └──────────────┘              │
                     ┌──────────▼──────────┐
                     │  llm_config 表 (SQLite)│  ← 持久化
                     │  profiles / active_id │
                     └──────────┬──────────┘
                                │ 启动加载 + 运行时热切换
                     ┌──────────▼──────────┐
                     │  Arc<Mutex<dyn LlmService>>  │  ← 全局可切换适配器
                     │  (OpenAiAdapter 封装)        │
                     └──────────┬──────────┘
                                │
          ┌─────────────────────┼─────────────────────┐
          │                     │                     │
  ┌───────▼──────┐  ┌──────────▼──────┐  ┌──────────▼──────┐
  │ OutlineService│  │ WritingService  │  │ QualityService  │
  │ generate_     │  │ write_section   │  │ review_section  │
  │ outline       │  │                 │  │                 │
  └──────────────┘  └─────────────────┘  └─────────────────┘
```

---

## 十六、v1.2.4 三大 Bug 整改实施记录（2026-05-28）

### 改造概述

针对 v1.2.3 诊断的三个 Bug，执行了以下核心改造：

| 改造项                   | 涉及 Bug      | 改造类型 | 状态    |
| ------------------------ | ------------- | -------- | ------- |
| LLM 配置 SQLite 持久化   | Bug 3 / Bug 5 | 架构重构 | ✅ 完成 |
| DynamicLlmAdapter 热切换 | Bug 3         | 新增组件 | ✅ 完成 |
| DeepSeek 预设 + KB 修正  | Bug 4 / Bug 5 | 前端修正 | ✅ 完成 |

---

### 16.1 新增文件清单

| 文件                                                         | 说明                                                     |
| ------------------------------------------------------------ | -------------------------------------------------------- |
| `pengen-infrastructure/src/persistence/llm_config_repo.rs` | `SqliteLlmConfigRepo` — LLM 配置 SQLite 仓储实现      |
| `pengen-infrastructure/src/llm/dynamic_adapter.rs`         | `DynamicLlmAdapter` — 运行时可热切换的 LLM 适配器封装 |

### 16.2 修改文件清单

| 文件                                                              | 改动                                                                                         |
| ----------------------------------------------------------------- | -------------------------------------------------------------------------------------------- |
| `pengen-infrastructure/src/persistence/migrations/001_init.sql` | 新增 `llm_config` 表                                                                       |
| `pengen-domain/src/traits/repository.rs`                        | 新增 `LlmConfigRepository` trait                                                           |
| `pengen-infrastructure/src/persistence/mod.rs`                  | 注册 `llm_config_repo` 模块                                                                |
| `pengen-infrastructure/src/llm/mod.rs`                          | 注册 `dynamic_adapter` 模块                                                                |
| `pengen-server/src/state.rs`                                    | `init_services()` 从 DB 加载 LLM 配置；AppState 新增 `dynamic_llm` + `llm_config_repo` |
| `pengen-server/src/handlers/llm.rs`                             | 移除 `static Mutex`；get/save 改用 DB 持久化；save 触发热切换                              |
| `pengen-server/src/models.rs`                                   | `LLMConfigRequest` 加 `Serialize` derive                                                 |
| `frontend/src/types/llm.ts`                                     | `LLM_PRESETS` 添加 DeepSeek 预设                                                           |
| `frontend/src/pages/KnowledgeBase.tsx`                          | Dragger `accept` 改为 `.txt,.md`，提示文案对齐后端能力                                   |

---

### 16.3 架构变更详解

#### 16.3.1 LLM 配置生命周期（改造后）

```
┌──────────────────────────────────────────────────────────────────┐
│                     LLM 配置——全新统一架构                         │
│                                                                  │
│  ┌──────────────┐                                                │
│  │ 前端 LLM 控制台│──▶── PUT /api/v1/llm/config                    │
│  └──────────────┘        │                                       │
│                           ▼                                       │
│              ┌─────────────────────────┐                         │
│              │  handlers/llm.rs        │                         │
│              │  save_llm_config()      │                         │
│              │                         │                         │
│              │  ① 序列化 → JSON        │                         │
│              │  ② llm_config_repo      │                         │
│              │     .save_config_json() │                         │
│              │  ③ hot_swap_active_     │                         │
│              │     profile()           │                         │
│              └──────┬───────┬──────────┘                         │
│                     │       │                                    │
│                     ▼       ▼                                    │
│     ┌──────────────────┐  ┌───────────────────────────┐         │
│     │ llm_config 表     │  │ DynamicLlmAdapter.swap()   │         │
│     │ (SQLite 持久化)   │  │ ↓ 替换内部 Arc<dyn        │         │
│     │                   │  │   LlmService>              │         │
│     │ id: "default"     │  │                           │         │
│     │ config_json: JSON │  │ 所有服务自动使用新适配器:    │         │
│     │ updated_at: time  │  │ · OutlineService           │         │
│     └──────────────────┘  │ · WritingService           │         │
│                           │ · QualityService           │         │
│  ┌──────────────────────┐ │ · KnowledgeService         │         │
│  │ 启动加载链路:          │ │                           │         │
│  │ DB → env → placeholder│─┴───────────────────────────┘         │
│  └──────────────────────┘                                        │
└──────────────────────────────────────────────────────────────────┘
```

#### 16.3.2 DynamicLlmAdapter 设计

```rust
pub struct DynamicLlmAdapter {
    inner: RwLock<Arc<dyn LlmService>>,  // 可替换的内部适配器
}

impl DynamicLlmAdapter {
    pub fn new(adapter: Arc<dyn LlmService>) -> Self;
    pub fn swap(&self, new_adapter: Arc<dyn LlmService>);  // 运行时热切换
}

// DynamicLlmAdapter 实现了 LlmService trait
// 所有方法委托给 inner.read() → 当前活跃适配器
// 因此 swap 后所有调用自动路由到新适配器
```

**关键设计决策**：

- 使用 `Arc<RwLock<Arc<dyn LlmService>>>` 而非 `Arc<Mutex<...>>` — 读多写少场景
- `DynamicLlmAdapter` 自身实现 `LlmService`，因此所有服务无需修改接口代码
- `swap()` 仅在 `save_llm_config()` 中调用，写入频率极低

#### 16.3.3 LLM 凭证加载优先级（启动时）

```
load_llm_credentials()
  │
  ├─ ① 尝试从 llm_config 表加载
  │    ├─ 找到 active_profile_id 对应的档案
  │    ├─ api_key 和 base_url 均非空 → 使用该配置 ✓ (最高优先级)
  │    └─ 否则 → 继续
  │
  ├─ ② 读取环境变量
  │    ├─ ARK_API_KEY / OPENAI_API_KEY
  │    ├─ ARK_BASE_URL / OPENAI_BASE_URL
  │    └─ 至少 api_key 非空 → 使用 env ✓
  │
  └─ ③ 兜底
       └─ api_key="sk-xxx", base_url="https://api.openai.com/v1"
          ⚠ warn: "未设置 LLM API Key，请在 LLM 控制台配置有效的 Key。"
```

#### 16.3.4 保存 → 持久化 → 热切换（完整生命周期）

```
┌─────────────────────────────────────────────────────────────┐
│  用户在前端 LLM 控制台配置 DeepSeek 并保存                    │
│                                                             │
│  POST/PUT { profiles: [{ provider:"deepseek",               │
│            api_key:"sk-real-key", base_url:"https://..." }], │
│            active_profile_id: "deepseek-1" }                │
│                                                             │
│  ▼                                                          │
│  save_llm_config()                                          │
│  ├─ ① serde_json::to_string(&req) → config_json             │
│  ├─ ② llm_config_repo.save_config_json(config_json)         │
│  │     └─ INSERT OR REPLACE INTO llm_config                 │
│  │        VALUES ('default', '{...json...}', '2026-05-28T..')│
│  ├─ ③ hot_swap_active_profile(state, req)                   │
│  │     ├─ 查找 active_profile_id 对应档案                    │
│  │     ├─ 创建新 OpenAiAdapter(api_key, base_url)            │
│  │     └─ dynamic_llm.swap(new_adapter)                     │
│  └─ 返回 { success: true }                                   │
│                                                             │
│  结果:                                                       │
│  · 数据库 llm_config 表 ← DeepSeek 配置已持久化               │
│  · DynamicLlmAdapter 内部 ← 已切换到 DeepSeek 适配器          │
│  · 所有服务调用立即生效（无需重启）                            │
│  · 下次启动自动从 DB 加载 DeepSeek 配置                        │
└─────────────────────────────────────────────────────────────┘
```

---

### 16.4 前端改造详情

#### 16.4.1 DeepSeek 预设新增

**文件**: `frontend/src/types/llm.ts`

```typescript
export const LLM_PRESETS: LLMPreset[] = [
  { key: 'openai', ... },
  {
    key: 'deepseek',           // ✨ 新增
    label: 'DeepSeek',
    protocol: 'openai',        // DeepSeek 兼容 OpenAI 协议
    default_model: 'deepseek-chat',
    default_base_url: 'https://api.deepseek.com/v1',
  },
  { key: 'anthropic', ... },
  { key: 'doubao', ... },
  { key: 'custom', ... },
];
```

#### 16.4.2 知识库上传格式修正

**文件**: `frontend/src/pages/KnowledgeBase.tsx`

| 属性       | 改造前                                                  | 改造后                                              | 说明               |
| ---------- | ------------------------------------------------------- | --------------------------------------------------- | ------------------ |
| `accept` | `.pdf,.docx,.txt,.html,.htm,.md`                      | `.txt,.md`                                        | 与后端实际能力对齐 |
| 提示文案   | `支持 PDF、Word (DOCX)、HTML、纯文本 (TXT)、Markdown` | `纯文本 (TXT)、Markdown（PDF/DOCX 解析即将上线）` | 明确当前能力边界   |

---

### 16.5 验证结果

| 验证项                                   | 结果                    |
| ---------------------------------------- | ----------------------- |
| `cargo check -p pengen-server`         | ✅ 编译成功，仅预存警告 |
| `npx tsc --noEmit` (frontend)          | ✅ 类型检查通过         |
| `cargo check -p pengen-infrastructure` | ✅ 编译成功             |

### 16.6 兼容性说明

- **数据库**：`llm_config` 表通过 `CREATE TABLE IF NOT EXISTS` 创建，与现有迁移兼容，无需清库
- **API**：`GET /api/v1/llm/config` 和 `PUT /api/v1/llm/config` 签名不变（均接受 `State<AppState>`，axum 自动提取）
- **服务接口**：`DynamicLlmAdapter` 实现 `LlmService` trait，对 `OutlineService` / `WritingService` / `QualityService` / `KnowledgeService` 完全透明

### 16.7 后续规划

| 编号   | 任务                                                                   | 优先级 |
| ------ | ---------------------------------------------------------------------- | ------ |
| 16.7-1 | 知识库 PDF/DOCX 解析接入（后端 `parser` 模块已存在，需接入 handler） | 🟡 中  |
| 16.7-2 | LLM 配置多档案管理 UI（导入/导出/克隆档案）                            | 🟡 中  |
| 16.7-3 | api_key 加密存储（当前明文存 SQLite）                                  | 🟢 低  |
| 16.7-4 | LLM 配置变更审计日志                                                   | 🟢 低  |

## 十七、v1.2.5 大纲无显示 + PDF/DOCX 上传支持 整改（2026-05-28）

### 概览

| Bug 编号 | 现象                                              | 严重程度        |
| -------- | ------------------------------------------------- | --------------- |
| Bug A    | 项目创建后点击「生成大纲」→ 论文大纲框无内容显示 | 🔴 阻塞核心功能 |
| Bug B    | 知识库只能上传 TXT/MD，PDF/DOCX 等格式无法上传    | 🟡 功能受限     |

---

### Bug A：大纲生成 → 无显示

#### 17.1.1 用户操作路径

```
Dashboard → 新建/选择项目 → 进入 WritingWorkbench（写作工作台）
  → 点击「生成大纲」按钮
  → 预期：论文大纲树中显示章节结构
  → 实际：大纲框空白，无任何内容
```

#### 17.1.2 完整调用链追踪

```
前端 WritingWorkbench.tsx L180 handleGenerateOutline()
  → useOutlineStore.generateOutline(projectId)
  → projectApi.generateOutline(projectId)                [api/project.ts:L38]
  → POST /api/projects/{id}/outline/generate
  → handlers::writing::generate_outline()                 [writing.rs:L231]
  → OutlineService::generate_outline()                   [outline/mod.rs:L27]
  → self.llm.generate(request)                           ← 🔴 关键调用
  → DynamicLlmAdapter::generate()                        [dynamic_adapter.rs]
    → inner.read() → 当前 OpenAiAdapter → generate()
    → 发送 HTTP POST 到 LLM API
    → body: { "model": "default", ... }                   ← 🔴🔴 根因！
```

#### 17.1.3 根因：OpenAiAdapter 硬编码 model="default"

**文件**：`pengen-infrastructure/src/llm/openai_adapter.rs` L72 / L113

```rust
let body = serde_json::json!({
    "model": "default",    // ← 硬编码！永远是 "default"
    "messages": [...],
    "temperature": ...,
    ...
});
```

**问题链**：

1. `OpenAiAdapter::new()` 只接受 `(api_key, base_url, embedding_model)` 三个参数

   - `embedding_model` 仅用于 `embed()` 方法，不影响 chat
   - **没有 `chat_model` 参数！**
2. `LlmRequest` 结构体没有 `model` 字段

   ```rust
   pub struct LlmRequest {
       pub messages: Vec<ChatMessage>,
       pub temperature: Option<f32>,
       pub max_tokens: Option<u32>,
       pub stream: bool,
       // ❌ 没有 model 字段！
   }
   ```
3. `stream_generate()` 和 `generate()` 中硬编码 `"model": "default"`

   - DeepSeek API 拒绝此值：`"The supported API model names are deepseek-v4-pro or deepseek-v4-flash, but you passed default."`
4. `hot_swap_active_profile()` 创建新适配器时也不传 chat model

   ```rust
   // handlers/llm.rs L156-L160
   let new_adapter = Arc::new(OpenAiAdapter::new(
       profile.api_key.clone(),
       profile.base_url.clone(),
       "text-embedding-3-small",  // ← 只传 embedding_model，不传 chat_model！
   ));
   ```

**实测验证**：

```
POST /api/projects/{id}/outline/generate
→ 后端日志: LLM 请求失败 (400): "but you passed default"
→ 前端: success: false, message: "...you passed default..."
→ axios 拦截器: message.error("...you passed default...")
→ store: error 已设置，nodes 保持 []
→ UI: treeData = [] → 大纲为空
→ handleGenerateOutline 中 store.generateOutline 不 re-throw 错误
→ message.success("大纲生成中，请稍候…")  ← 误导！实际失败了
```

#### 17.1.4 数据流对比（发送 vs 期望）

| 环节          | 当前值                                           | 期望值                                                |
| ------------- | ------------------------------------------------ | ----------------------------------------------------- |
| LLM 配置保存  | api_key + base_url 已正确持久化                  | ✅ 正常                                               |
| 启动加载      | env/DB → api_key + base_url                     | ✅ 正常                                               |
| 热切换适配器  | api_key + base_url +`"text-embedding-3-small"` | ❌ 缺 chat_model                                      |
| API 请求 body | `"model": "default"`                           | `"model": "deepseek-chat"` 或 `"deepseek-v4-pro"` |
| 错误处理      | store 吞异常，UI 误报成功                        | 应 re-throw 或检查 store.error                        |

#### 17.1.5 影响范围

| 功能     | 是否受影响    | 原因                                                       |
| -------- | ------------- | ---------------------------------------------------------- |
| 生成大纲 | 🔴 完全阻塞   | `OutlineService::generate_outline` → `llm.generate()` |
| 章节写作 | 🔴 完全阻塞   | `WritingService::write_section` → `llm.generate()`    |
| 质量审阅 | 🔴 完全阻塞   | `QualityService::review_full` → `llm.generate()`      |
| 自动驾驶 | 🔴 全阶段阻塞 | Autopilot 依赖上述三项                                     |
| LLM 测试 | ✅ 不受影响   | `test_llm` 直接用 reqwest 发请求，不经过 OpenAiAdapter   |
| 前端显示 | 🟡 UX 误导    | 失败时误显示"大纲生成中，请稍候…"                         |

#### 17.1.6 整改方案

**方案 1：最小改动 — 添加 chat_model 参数到 OpenAiAdapter**

| 编号 | 位置                   | 改动                                                                                                   |
| ---- | ---------------------- | ------------------------------------------------------------------------------------------------------ |
| A-1  | `openai_adapter.rs`  | `OpenAiAdapter` 新增 `chat_model: String` 字段                                                     |
| A-2  | `openai_adapter.rs`  | `new()` 签名改为 `(api_key, base_url, chat_model, embedding_model)`                                |
| A-3  | `openai_adapter.rs`  | `stream_generate()` / `generate()` 中 `"model"` 改为 `self.chat_model`                         |
| A-4  | `state.rs`           | `load_llm_credentials()` 返回值从 `(String, String)` 改为 `(String, String, String)`，加载 model |
| A-5  | `handlers/llm.rs`    | `hot_swap_active_profile()` 传入 `profile.model`                                                   |
| A-6  | `handlers/llm.rs`    | `load_config_from_db_or_env()` 返回值增加 model 字段                                                 |
| A-7  | `useOutlineStore.ts` | `generateOutline` 失败时 re-throw 错误（或 UI 检查 store.error）                                     |

**方案 2（可选）— 添加 model 字段到 LlmRequest**

为未来多模型调度铺路：`LlmRequest` 新增 `model: Option<String>`，适配器优先用 request 中的 model，fallback 到 `self.chat_model`。

> **本次采用方案 1**（最小安全改动），方案 2 作为后续规划。

---

### Bug B：PDF/DOCX 知识库上传不支持

#### 17.2.1 用户操作路径

```
知识库页面 → 点击/拖拽 PDF 或 DOCX 文件
  → 预期：文件解析入库，显示在文档列表中
  → 实际：无反应，文件未添加（v1.2.4 的 accept 已限制为 .txt,.md）
```

#### 17.2.2 完整调用链追踪

```
前端 KnowledgeBase.tsx L94 handleUpload()
  → knowledgeApi.uploadDocument(file)
  → POST /api/knowledge/upload (multipart/form-data)
  → handlers::knowledge::upload_document()            [knowledge.rs:L83]
  → FileType::from_extension(ext)                     [value_objects.rs:L14]
  → match file_type {
        FileType::Txt => 直接 UTF-8 解码文本 ✅
        _ => 返回 error "暂不支持 Pdf 格式上传..." ❌  ← 🔴 只处理 TXT
    }
```

#### 17.2.3 根因：解析器模块存在但未实现 + Handler 未接入

**三层问题**：

**第一层 — 解析器是 stub（桩代码）**：

| 文件                | 当前实现                               | 状态          |
| ------------------- | -------------------------------------- | ------------- |
| `parsers/pdf.rs`  | `anyhow::bail!("PDF 解析暂未实现")`  | ❌ Stub       |
| `parsers/docx.rs` | `anyhow::bail!("DOCX 解析暂未实现")` | ❌ Stub       |
| `parsers/html.rs` | `Ok(html_content.to_string())`       | 🟡 无实际解析 |
| `parsers/txt.rs`  | 正常工作                               | ✅            |

**第二层 — upload_document handler 不支持多格式**：

`handlers/knowledge.rs` L114-L130 的 `match &file_type` 只有 `FileType::Txt` 分支，
其余全部进入 `_` 分支返回错误。

**第三层 — 缺少 PDF/DOCX 解析依赖**：

`pengen-infrastructure/Cargo.toml` 中没有 PDF/DOCX 解析相关 crate。

#### 17.2.4 整改方案

| 编号 | 文件                           | 改动                                                                                                |
| ---- | ------------------------------ | --------------------------------------------------------------------------------------------------- |
| B-1  | `Cargo.toml`                 | 添加 `pdf-extract`（纯 Rust PDF 文本提取）+ `zip`（DOCX ZIP 解压）依赖                          |
| B-2  | `parsers/pdf.rs`             | 实现 `parse_pdf`：将文件字节写入临时文件 → `pdf_extract::extract_text()` → 返回文本           |
| B-3  | `parsers/docx.rs`            | 实现 `parse_docx`：用 `zip` 读取 DOCX → 解析 `word/document.xml` 中 `<w:t>` 文本           |
| B-4  | `handlers/knowledge.rs`      | `upload_document` 新增 PDF/DOCX/HTML 分支：extension → parser → content → 入库                 |
| B-5  | `parsers/mod.rs`             | 新增 `parse_pdf_bytes()` / `parse_docx_bytes()` 接口（接收 `&[u8]`，用于 multipart 直接处理） |
| B-6  | `parsers/html.rs`            | 实现 `parse_html`：用 `scraper` 或简单正则去除标签                                              |
| B-7  | `frontend KnowledgeBase.tsx` | Dragger `accept` 恢复 `.pdf,.docx,.txt,.md,.html`，提示文案更新为真实能力                       |

#### 17.2.5 解析器架构设计

```
upload_document (handler)
  │
  ├─ 扩展名 → FileType
  │
  ├─ FileType::Txt | Md
  │    └─ String::from_utf8(bytes) → content
  │
  ├─ FileType::Pdf
  │    └─ parsers::pdf::parse_pdf_from_bytes(&bytes)
  │         ├─ 写入临时文件（TempDir）
  │         ├─ pdf_extract::extract_text(path)
  │         └─ 清理临时文件
  │
  ├─ FileType::Docx
  │    └─ parsers::docx::parse_docx_from_bytes(&bytes)
  │         ├─ zip::ZipArchive::new(Cursor::new(bytes))
  │         ├─ 读取 word/document.xml
  │         ├─ 正则提取 <w:t> 标签内文本
  │         └─ 返回纯文本
  │
  └─ FileType::Html
       └─ parsers::html::parse_html(&String::from_utf8(bytes))
            ├─ 正则去除 <script>, <style>, HTML 标签
            └─ 返回纯文本
```

---

### 17.3 前端交互 Bug（附带修复）

#### store.generateOutline 异常吞没

**文件**：`frontend/src/stores/useOutlineStore.ts` L46-L52

```typescript
generateOutline: async (projectId) => {
    set({ loading: true, error: null });
    try {
      const nodes = await projectApi.generateOutline(projectId);
      set({ nodes, loading: false });
    } catch (e: any) {
      set({ error: e.message || "生成大纲失败", loading: false });
      // ❌ 不 re-throw！handleGenerateOutline 不知道失败
    }
},
```

**后果**：`handleGenerateOutline` 的 try 永远成功 → 永远显示 `message.success("大纲生成中，请稍候…")`，即使大纲生成为空。

**修复**：追加 `throw e;` 在 catch 块末尾，让调用方感知失败。

---

### 17.4 整改执行清单

| 编号 | 文件                          | 类型                                      | 优先级 | 预估 |
| ---- | ----------------------------- | ----------------------------------------- | ------ | ---- |
| A-1  | `openai_adapter.rs` L11-L14 | 新增字段 + 改构造函数                     | 🔴     | 行   |
| A-2  | `openai_adapter.rs` L72     | `"default"` → `self.chat_model`      | 🔴     | 行   |
| A-3  | `openai_adapter.rs` L113    | `"default"` → `self.chat_model`      | 🔴     | 行   |
| A-4  | `state.rs` L42-L47          | 改 `load_llm_credentials` 返回值        | 🔴     | 行   |
| A-5  | `handlers/llm.rs` L156-L160 | 改 `hot_swap` 传 model                  | 🔴     | 行   |
| A-6  | `handlers/llm.rs` L137-L149 | `load_config_from_db_or_env` 增加 model | 🔴     | 行   |
| A-7  | `useOutlineStore.ts` L51    | catch 中追加 `throw e`                  | 🟡     | 行   |
| B-1  | `Cargo.toml`                | 添加 `pdf-extract` + `zip`            | 🟡     | 行   |
| B-2  | `parsers/pdf.rs`            | 实现 `parse_pdf_from_bytes`             | 🟡     | 函数 |
| B-3  | `parsers/docx.rs`           | 实现 `parse_docx_from_bytes`            | 🟡     | 函数 |
| B-4  | `parsers/html.rs`           | 实现 `parse_html_bytes`                 | 🟡     | 函数 |
| B-5  | `parsers/mod.rs`            | 注册新接口                                | 🟡     | 行   |
| B-6  | `handlers/knowledge.rs`     | `upload_document` 多格式分支            | 🟡     | 块   |

---

## 十八、v1.2.6 五大 Bug 分析与整改实施记录（2026-05-29）

> **版本**：1.2.6 | **最后更新**：2026-05-29

### 18.1 问题全景总览

| Bug ID   | 现象                                                                    | 根因                                                          | 影响模块                                   | 严重度 |
| -------- | ----------------------------------------------------------------------- | ------------------------------------------------------------- | ------------------------------------------ | ------ |
| 🔴 BUG-1 | 知识库上传后后端 panic：`start byte index 512 is not a char boundary` | `split_into_chunks` 字节级切片截断中文字符                  | knowledge/mod.rs                           | 致命   |
| 🔴 BUG-2 | 所有 LLM 调用使用 gpt-4o，用户无法连接                                  | 多处硬编码 `"gpt-4o"` 作为默认模型                          | 全部 LLM 路径                              | 致命   |
| 🔴 BUG-3 | 知识库上传后前端不显示文档（后端有记录）                                | 后端 panic 导致 HTTP 连接断开，前端 catch 不调用 `loadDocs` | KnowledgeBase.tsx                          | 高     |
| 🔴 BUG-4 | 点击"启动自动驾驶"页面显示"出错"                                        | SSE 命名事件不匹配 + 流提前关闭触发 EventSource.onerror       | handlers/writing.rs + WritingWorkbench.tsx | 高     |
| 🟡 BUG-5 | Vite proxy 报 `socket hang up`                                        | 后端 panic 导致连接异常断开（BUG-1 的连锁反应）               | 代理层                                     | 中     |

### 18.2 BUG-1：知识库切片 byte boundary panic

#### 18.2.1 现象

```
thread 'tokio-rt-worker' panicked at pengen-application\src\knowledge\mod.rs:107:36:
start byte index 512 is not a char boundary; it is inside '指' (bytes 511..514) of ...
```

上传包含中文内容的文档时，后端直接崩溃。

#### 18.2.2 调用链

```
前端 KnowledgeBase → uploadDocument(file)
    → POST /api/knowledge/upload (multipart/form-data)
    → handlers/knowledge.rs: upload_document()
    → KnowledgeService::add_document()
    → split_into_chunks(content, 512)  ← PANIC
```

#### 18.2.3 根因分析

`split_into_chunks` 使用字节索引切片 UTF-8 字符串：

```rust
// ❌ 错误：直接用 byte_end 切片，可能截断多字节中文字符
let end = (start + chunk_size).min(text.len());
let chunk = text[start..actual_end].trim().to_string();
```

当 `chunk_size = 512` 且该位置恰好落在 CJK 三字节字符（如"指"）中间时，`text[start..end]` 触发 panic。

**UTF-8 编码规则**：

- 英文字符：1 字节
- 中文字符：3 字节（U+0000–U+FFFF 范围）
- 每 512 字节约含 170 个中文汉字，边界对齐概率极高 → 大量 panic

#### 18.2.4 修复方案

使用 `ceil_char_boundary` 将字节索引调整到最近的 UTF-8 字符边界：

```rust
// ✅ 修复：使用 ceil_char_boundary 确保切片边界落在字符边界上
fn split_into_chunks(text: &str, chunk_size: usize) -> Vec<String> {
    let mut chunks = Vec::new();
    let mut byte_start = 0;
    while byte_start < text.len() {
        let byte_end = (byte_start + chunk_size).min(text.len());
        // 关键修复：向上取整到最近的字符边界
        let safe_end = if byte_end < text.len() {
            text.ceil_char_boundary(byte_end)
        } else {
            byte_end
        };
        // 向后扩展至完整段落结束
        let mut actual_end = safe_end;
        if safe_end < text.len() {
            if let Some(pos) = text[safe_end..].find("\n\n") {
                actual_end = safe_end + pos;
            }
        }
        actual_end = actual_end.min(text.len());
        let chunk = text[byte_start..actual_end].trim().to_string();
        if !chunk.is_empty() {
            chunks.push(chunk);
        }
        byte_start = actual_end;
    }
    chunks
}
```

**影响文件**：[pengen-application/src/knowledge/mod.rs](file:///d:/trae%20project/29agent/PenGen/pengen-application/src/knowledge/mod.rs)

### 18.3 BUG-2：LLM 模型统一为 deepseek-v4-pro

#### 18.3.1 根因分析

用户无法连接 gpt-4o。系统中存在 6 处硬编码默认模型为 `"gpt-4o"`：

| 位置           | 文件                                      | 原值                | 影响                                                         |
| -------------- | ----------------------------------------- | ------------------- | ------------------------------------------------------------ |
| 前端预设       | `frontend/src/types/llm.ts`             | `"deepseek-chat"` | 前端 LLM 配置面板默认值                                      |
| 数据库配置回退 | `pengen-server/src/state.rs:119`        | `"gpt-4o"`        | `load_config_from_db_or_env` 中 profile.model 缺失时的回退 |
| 环境变量回退 1 | `pengen-server/src/state.rs:141`        | `"gpt-4o"`        | `load_env_llm_profile` 中 LLM_MODEL 未设置时的回退         |
| 热切换回退     | `pengen-server/src/handlers/llm.rs:171` | `"gpt-4o"`        | `hot_swap` 中 profile.model 为空时的回退                   |
| 环境变量回退 2 | `pengen-server/src/handlers/llm.rs:206` | `"gpt-4o"`        | `env_llm_profile` 中 LLM_MODEL 未设置时的回退              |

#### 18.3.2 LLM 配置解析架构

```
项目启动
    │
    ├─▶ load_llm_credentials()  [state.rs]
    │       尝试从 DB 表 llm_configs 读取配置
    │       ├─ 找到 → 使用 DB 中的 api_key / base_url / model
    │       └─ 未找到 → 回退到环境变量
    │
    ├─▶ load_env_llm_profile()  [state.rs]
    │       从环境变量读取：
    │       LLM_API_KEY → api_key
    │       LLM_BASE_URL → base_url（回退：https://api.openai.com/v1）
    │       LLM_MODEL → model（回退：deepseek-v4-pro）
    │
    └─▶ 运行时 LLM 热切换  [handlers/llm.rs]
    │       PUT /api/v1/llm/config → 更新内存中的 DynamicLlmAdapter
    │       回退：env_llm_profile
    │
    └─▶ 所有 LLM 调用 → DynamicLlmAdapter.complete()
            根据 adapter 配置的 model 字段发送请求
```

#### 18.3.3 修复

全部 6 处 `"gpt-4o"` / `"deepseek-chat"` 改为 `"deepseek-v4-pro"`。

**影响文件**：

- [frontend/src/types/llm.ts](file:///d:/trae%20project/29agent/PenGen/frontend/src/types/llm.ts)
- [pengen-server/src/state.rs](file:///d:/trae%20project/29agent/PenGen/pengen-server/src/state.rs)
- [pengen-server/src/handlers/llm.rs](file:///d:/trae%20project/29agent/PenGen/pengen-server/src/handlers/llm.rs)

### 18.4 BUG-3：知识库上传后前端不显示文档

#### 18.4.1 数据流

```
用户选择文件 → Dragger.onChange
    → handleUpload() [KnowledgeBase.tsx]
        → knowledgeApi.uploadDocument(file)    ← 调用后端 API
        → message.success(...)                  ← 仅成功时执行
        → loadDocs()                            ← 仅成功时执行（刷新列表）
    → catch: onError(err)                       ← 失败时不刷新、无提示
```

#### 18.4.2 根因链

```
split_into_chunks  panic
    → 后端线程崩溃，HTTP 响应未发送
    → 前端 axios 收到 socket hang up（ECONNRESET）
    → try 抛出异常 → catch 仅调用 onError(err)，无 loadDocs()、无 user message
    → 前端文档列表保持不变
```

但由于 BUG-1 修复后不再 panic，`uploadDocument` 将正常返回，`loadDocs()` 也会正常执行。

#### 18.4.3 额外修复：错误提示

catch 块中追加 `message.error` 展示具体错误信息：

```typescript
// ✅ 修复后
catch (err: any) {
    message.error(err?.message || `${file.name} 上传失败`);  // 新增：用户提示
    onError?.(err);
}
```

**影响文件**：[frontend/src/pages/KnowledgeBase.tsx](file:///d:/trae%20project/29agent/PenGen/frontend/src/pages/KnowledgeBase.tsx)

### 18.5 BUG-4：自动驾驶 SSE 事件不匹配导致"出错"

#### 18.5.1 现象

点击"启动自动驾驶" → 页面显示"出错"标签，自动驾驶无法正常工作。

#### 18.5.2 根因分析（两层问题）

**问题 A：SSE 命名事件不被 `onmessage` 接收**

后端发送带 `event:` 声明的 SSE 事件：

```
event: status      ← 命名事件
data: {"phase":"idle","message":"自动驾驶已连接",...}

event: complete    ← 命名事件
data: {"session_id":"...","message":"会话信息已就绪"}
```

前端使用 `eventSource.onmessage` 监听：

```typescript
// ❌ onmessage 仅接收无 event: 声明的消息
// 命名事件（status/complete/error）需要 addEventListener 单独监听
eventSource.onmessage = (event) => { ... }
```

**SSE 事件分发规则**：

| 服务端发送                           | EventSource 事件类型 | 触发回调                            |
| ------------------------------------ | -------------------- | ----------------------------------- |
| `data: {...}\n\n`                  | `message`          | `onmessage` ✅                    |
| `event: status\ndata: {...}\n\n`   | `status`           | `addEventListener("status")` ❌   |
| `event: complete\ndata: {...}\n\n` | `complete`         | `addEventListener("complete")` ❌ |

结论：后端发送的是命名事件，前端用 `onmessage` 永远收不到，所有事件丢失。

**问题 B：SSE 流完成后触发 `EventSource.onerror`**

修复前的后端在发送完事件后流立即结束：

```rust
// ❌ 发送完两个事件后 stream 结束 → 连接关闭 → EventSource.onerror 触发
match session {
    Ok(Some(s)) => {
        yield status_event;
        yield complete_event;
        // 流结束 → 浏览器检测到连接关闭 → onerror → "出错"
    }
}
```

浏览器 `EventSource` 会在连接关闭时尝试重连，重连过程中触发 `onerror`。即使连接正常关闭，`onerror` 也可能被触发。

#### 18.5.3 SSE 数据流架构

```
前端                             后端
──                                ──
startAutopilot(projectId)
    → POST /autopilot/start
    ← session                     创建 DB 会话记录

new EventSource(stream_url)
    → GET /autopilot/stream
        ───────────────────────→  autopilot_sse() handler
                                     │
                                     ├─ 查询活跃会话
                                     ├─ 发送 phase_change 事件 (匿名)
                                     └─ 进入 keep-alive 循环
                                        │
data: {"type":"heartbeat"}      ←── 每 10 秒一次心跳
data: {"type":"heartbeat"}      ←── ...
data: {"type":"heartbeat"}      ←── ...

用户停止 / 页面关闭
eventSource.close()
    → 连接关闭                     ← 心跳循环中断
```

#### 18.5.4 修复方案

**后端修复**：[pengen-server/src/handlers/writing.rs](file:///d:/trae%20project/29agent/PenGen/pengen-server/src/handlers/writing.rs)

1. **移除命名事件**：`.event("status")` / `.event("complete")` / `.event("error")` 全部删除，统一使用匿名事件（`Event::default()`），确保 `onmessage` 能接收
2. **统一数据格式**：所有事件数据采用 `{"type": "...", "data": {...}}` 格式，与前端 `sseEvent.type` / `sseEvent.data` 匹配

```rust
// ✅ 修复后：匿名事件 + 统一数据格式
yield Ok(Event::default()
    .data(serde_json::json!({
        "type": "phase_change",
        "data": {
            "phase": format!("{:?}", s.current_phase).to_lowercase(),
            "message": "自动驾驶已连接"
        }
    }).to_string()));
```

3. **保持流存活**：事件发送后进入心跳循环，防止连接提前关闭触发 `onerror`

```rust
// 保持流存活，定期发送心跳，直到连接关闭
loop {
    tokio::time::sleep(std::time::Duration::from_secs(10)).await;
    yield Ok(Event::default()
        .data(serde_json::json!({
            "type": "heartbeat",
            "data": {}
        }).to_string()));
}
```

**前端修复**：[frontend/src/pages/WritingWorkbench.tsx](file:///d:/trae%20project/29agent/PenGen/frontend/src/pages/WritingWorkbench.tsx)

1. **过滤心跳**：忽略 `heartbeat` 类型事件，避免日志污染
2. **防止重复错误**：添加 `closedIntentional` 标志，避免 `onerror` 重复触发
3. **页面关闭清理**：注册 `beforeunload` 监听器，页面关闭时主动关闭 EventSource

```typescript
// ✅ 修复后
let closedIntentional = false;

eventSource.onmessage = (event) => {
    const sseEvent = JSON.parse(event.data);
    if (sseEvent.type === "heartbeat") return;  // 过滤心跳
    // ... 处理 phase_change / error / section_progress
};

eventSource.onerror = () => {
    if (closedIntentional) return;      // 防止重复
    closedIntentional = true;
    eventSource.close();
    setRunning(false);
    setPhaseStatus("error");
};

window.addEventListener("beforeunload", () => {
    closedIntentional = true;
    eventSource.close();
});
```

### 18.6 BUG-5：Vite proxy socket hang up

#### 18.6.1 现象

```
[vite] http proxy error: /api/knowledge/upload
Error: socket hang up
```

#### 18.6.2 根因

BUG-1（byte boundary panic）导致后端 Rust 线程崩溃，TCP 连接被操作系统强制关闭（RST），Vite 代理检测到对端非正常关闭 → `socket hang up`。

**因果链**：

```
split_into_chunks panic
    → tokio task 终止（不发送 HTTP 响应）
    → TCP 连接被 OS 重置（RST 包）
    → Vite proxy 收到 ECONNRESET
    → 打印 "socket hang up" 错误
```

#### 18.6.3 修复

无需额外修复。BUG-1 修复后 `split_into_chunks` 不再 panic，后端正常完成请求并返回 HTTP 200，TCP 连接正常关闭，`socket hang up` 自动消除。

### 18.7 整改执行清单

| 编号 | 文件                                        | 改动                                               | 类型    |
| ---- | ------------------------------------------- | -------------------------------------------------- | ------- |
| 1    | `pengen-application/src/knowledge/mod.rs` | `split_into_chunks` 使用 `ceil_char_boundary`  | 🔴 修复 |
| 2    | `frontend/src/types/llm.ts`               | `"deepseek-chat"` → `"deepseek-v4-pro"`       | 🔴 修复 |
| 3    | `pengen-server/src/state.rs` L119         | `"gpt-4o"` → `"deepseek-v4-pro"`              | 🔴 修复 |
| 4    | `pengen-server/src/state.rs` L141         | `"gpt-4o"` → `"deepseek-v4-pro"`              | 🔴 修复 |
| 5    | `pengen-server/src/handlers/llm.rs` L171  | `"gpt-4o"` → `"deepseek-v4-pro"`              | 🔴 修复 |
| 6    | `pengen-server/src/handlers/llm.rs` L206  | `"gpt-4o"` → `"deepseek-v4-pro"`              | 🔴 修复 |
| 7    | `frontend/src/pages/KnowledgeBase.tsx`    | catch 块追加 `message.error`                     | 🟡 加固 |
| 8    | `pengen-server/src/handlers/writing.rs`   | SSE：移除命名事件 + 统一数据格式 + 心跳循环        | 🔴 修复 |
| 9    | `frontend/src/pages/WritingWorkbench.tsx` | SSE：过滤心跳 + 防重复 onerror + beforeunload 清理 | 🔴 修复 |

### 18.8 修复依赖关系

```
BUG-1 (byte boundary panic)
    ├──▶ BUG-3 (前端不显示文档) — 修复后自动解除
    └──▶ BUG-5 (socket hang up)  — 修复后自动解除

BUG-2 (模型名称) — 独立修复

BUG-4 (SSE 事件不匹配) — 独立修复（后端 + 前端联动）

---

## 十九、v1.2.7 自动驾驶无内容输出 Bug 分析与整改实施（2026-05-29）

> **版本**：1.2.7 | **参考对标**：PlotPilot（墨枢）AutopilotDaemon | **最后更新**：2026-05-29

### 19.1 现象

- 点击"启动自动驾驶"后，按钮变为"暂停"，机制正确
- 但等待很久后**书写框（TextArea）中没有任何内容出现**
- 后端终端日志仅显示：
```

  INFO pengen_application::autopilot: 自动驾驶会话已创建: 171c...
  INFO pengen_application::autopilot: 自动驾驶会话已暂停: 6bcd...

```
- **没有任何"开始生成章节"或"章节完成"的日志**

### 19.2 根因分析

#### 19.2.1 根本原因：没有任何人调用实际的状态机执行方法

PenGen 的 `AutopilotService` 拥有完整的阶段方法：
- `run_outlining()` — 调用 LLM 生成大纲
- `run_writing()` — 逐节调用 LLM 生成正文
- `finalize()` — 完成归档

但是，**没有任何代码调用这些方法**。调用链完全断裂：

```

HTTP POST /autopilot/start
    → start_autopilot() handler       ← 仅创建 DB 会话记录
    → AutopilotService.start_session()
    → INSERT INTO autopilot_sessions  ← 仅写入数据库
    → 返回 "session_created"          ← 结束，不执行任何 LLM 调用

SSE GET /autopilot/stream
    → autopilot_sse() handler         ← 仅查询 DB 状态
    → AutopilotService.find_session()
    → SELECT FROM autopilot_sessions  ← 查到的会话始终是 Idle 状态
    → 发送 phase_change 事件 + 心跳    ← 没有任何内容生成事件

```

#### 19.2.2 PlotPilot（墨枢）的对比参照

PlotPilot 的 AutopilotDaemon 是 **一个长时间运行的后台进程**：

```python
# PlotPilot: application/engine/services/autopilot_daemon.py
class AutopilotDaemon:
    """自动驾驶守护进程 — 后台轮询运行状态机"""
  
    async def _run_loop(self):
        """主循环 — 读 DB 状态 → 推进阶段 → 调用 LLM → 写结果 → SSE 广播"""
        while self.active:
            order = await self.unit_of_work.autopilot_order.find_next_pending()
            if not order:
                await asyncio.sleep(2)  # 无任务时休眠
                continue
      
            if order.phase == "outline":
                await self._run_outlining(order)   # 实际调用 LLM
            elif order.phase == "writing":
                await self._run_writing(order)     # 实际调用 LLM
            elif order.phase == "finalizing":
                await self._run_finalize(order)    # 实际调用 LLM
```

关键区别：

| 维度                 | PenGen（v1.2.6）       | PlotPilot（墨枢）                                          |
| -------------------- | ---------------------- | ---------------------------------------------------------- |
| **后台任务**   | ❌ 不存在              | ✅`AutopilotDaemon._run_loop()`                          |
| **状态机执行** | ❌ 方法存在但从不调用  | ✅ 读取 DB 状态 → 推进阶段 → LLM 调用                    |
| **SSE 事件**   | 仅 phase_change + 心跳 | ✅`chapter_chunk` / `beat_complete` / `stage_change` |
| **内容生成**   | ❌ 无                  | ✅ 逐节流式生成 + 实时推送                                 |

#### 19.2.3 受影响的代码路径

```
pengen-application/src/autopilot/mod.rs
    AutopilotService {
        run_outlining()     ← 实现了，但从未被调用
        run_writing()       ← 实现了，但从未被调用
        finalize()          ← 实现了，但从未被调用
        start_session()     ← ✅ 被调用（仅写 DB）
        find_session()      ← ✅ 被调用（仅查 DB）
    }

pengen-server/src/handlers/writing.rs
    start_autopilot()       ← 调用 start_session → 返回
    autopilot_sse()         ← 调用 find_session → 发心跳
    ↑ 两个 handler 之间没有任何执行 phase 逻辑的代码
```

### 19.3 整改方案

#### 19.3.1 架构改造：引入 broadcast 事件通道 + 后台 tokio 任务

参照 PlotPilot 的 AutopilotDaemon 设计，改造 PenGen 的自动驾驶执行架构：

```
用户点击 "启动自动驾驶"
    │
    ├─▶ POST /autopilot/start  [start_autopilot handler]
    │       ├─▶ 1. AutopilotService.start_session() → 创建 DB 记录
    │       ├─▶ 2. 创建 tokio::sync::broadcast 通道
    │       ├─▶ 3. 将 event_tx 存入 AppState.autopilot_events
    │       └─▶ 4. tokio::spawn(AutopilotService.run_autopilot_loop())
    │               │
    │               └─▶ [后台任务] 异步执行：
    │                       ├─▶ run_outlining(session, title, discipline)
    │                       │       → LLM 生成大纲
    │                       │       → event_tx.send(phase_change: "writing")
    │                       │
    │                       ├─▶ run_writing_with_events(session, &event_tx)
    │                       │       ├─▶ for each section:
    │                       │       │   ├─▶ event_tx.send(section_progress)
    │                       │       │   ├─▶ generate_section_stream → LLM
    │                       │       │   ├─▶ save_section_content → DB
    │                       │       │   └─▶ event_tx.send(section_complete)
    │                       │       └─▶ ...
    │                       │
    │                       └─▶ finalize(session)
    │                               → event_tx.send(phase_change: "completed")
    │                               → event_tx 被 drop → channel 关闭
    │
    └─▶ GET /autopilot/stream  [autopilot_sse handler]
            ├─▶ 从 AppState.autopilot_events 获取 event_tx
            ├─▶ let mut rx = event_tx.subscribe()  ← 订阅
            └─▶ loop: tokio::select! {
                    rx.recv() → 转发事件到 SSE 前端
                    sleep(15s) → 心跳保活
                }
```

#### 19.3.2 新增数据结构

**AutopilotEvent** — SSE 推送事件的标准化结构：

```rust
#[derive(Clone, Debug, Serialize)]
pub struct AutopilotEvent {
    #[serde(rename = "type")]
    pub event_type: String,     // "phase_change" | "section_progress" | "section_complete" | "error"
    pub message: String,         // 人类可读描述
    pub data: Value,             // 结构化负载数据
    pub timestamp: Option<String>,
}
```

事件类型对照表：

| event_type           | data 字段                                                            | 前端响应                              |
| -------------------- | -------------------------------------------------------------------- | ------------------------------------- |
| `phase_change`     | `{"phase": "outlining"                                               | "writing"                             |
| `section_progress` | `{"section_id", "section_title", "current_words", "target_words"}` | 日志显示进度                          |
| `section_complete` | `{"section_id", "section_title", "word_count"}`                    | 刷新大纲树 + 自动加载该节内容到编辑器 |
| `error`            | `{"message"}`                                                      | 日志显示错误                          |

#### 19.3.3 AppState 扩展

```rust
// pengen-server/src/state.rs
pub struct AppState {
    // ... 现有字段
    pub autopilot_events: Arc<Mutex<HashMap<Uuid, broadcast::Sender<AutopilotEvent>>>>,
    //  key = project_id, value = 广播发送器（SSE handler 通过 subscribe() 获取接收器）
}
```

### 19.4 数据流全景图（修复后）

```
┌────────────────────┐              ┌────────────────────────────┐
│   前端浏览器        │              │     后端 (pengen-server)     │
│                    │              │                            │
│ 点击"启动自动驾驶"  │  HTTP POST   │ start_autopilot handler     │
│ ───────────────────┼──────────────▶                             │
│                    │              │ 1. 创建 DB 会话              │
│                    │              │ 2. 创建 broadcast channel    │
│                    │              │ 3. 存储 event_tx → AppState   │
│                    │              │ 4. tokio::spawn(后台任务)     │
│                    │  ◀───────────│ 5. 返回 session JSON         │
│                    │              │                            │
│ 建立 SSE 连接       │  HTTP GET    │ autopilot_sse handler       │
│ ───────────────────┼──────────────▶                             │
│                    │              │ 6. 从 AppState 获取 event_tx  │
│                    │              │ 7. rx = event_tx.subscribe() │
│                    │              │                            │
│                    │              ════════ [后台任务并行执行] ═══════
│                    │              │                            │
│                    │              │ 8. run_outlining()           │
│                    │              │    → LLM 生成大纲            │
│                    │              │    → event_tx.send(          │
│                    │              │        phase_change:"writing")│
│                    │  SSE Event   │                              │
│                    │ ◀───────────│ 9. rx.recv() → SSE 推送到前端  │
│                    │              │                              │
│                    │              │ 10. run_writing_with_events() │
│                    │              │     for each section:        │
│                    │              │     a. event_tx.send(        │
│                    │              │          section_progress)    │
│                    │  SSE Event   │                              │
│                    │ ◀───────────│ b. rx.recv() → 前端日志更新   │
│                    │              │                              │
│                    │              │     c. generate_section_stream│
│                    │              │        → LLM 流式生成       │
│                    │              │                              │
│                    │              │     d. save_section_content()│
│                    │              │        → 写入 DB             │
│                    │              │                              │
│                    │              │     e. event_tx.send(        │
│                    │              │          section_complete)    │
│                    │  SSE Event   │                              │
│                    │ ◀───────────│ f. rx.recv() → 前端刷新大纲   │
│                    │              │    + 自动加载节内容到编辑器   │
│                    │              │                              │
│                    │              │ 11. finalize()               │
│                    │              │     event_tx.send(           │
│                    │              │        phase_change:"completed")│
│                    │              │                              │
│                    │              │ 12. event_tx drop → channel 关闭│
│                    │  SSE Event   │                              │
│                    │ ◀───────────│ 13. RecvError::Closed →      │
│                    │              │     发送 "autopilot_closed"  │
│                    │              │                              │
│  eventSource.close()│             │                              │
│   + 刷新大纲树      │             │                              │
│  + 编辑器显示内容   │             │                              │
└────────────────────┘              └────────────────────────────┘
```

### 19.5 前端事件处理增强

#### 19.5.1 section_complete 事件处理

当后台任务写完一个章节后，前端收到 `section_complete` 事件：

```typescript
if (eventType === "section_complete") {
    // 1. 记录日志
    addLog({ message: `章节完成: ${title}（${wordCount} 字）` });
  
    // 2. 刷新大纲树（标记该节点为 "完成" 状态）
    fetchOutline(projectId);
  
    // 3. 如果该节是当前选中的节点，自动加载其内容到编辑器
    if (data.section_id === activeNodeIdRef.current) {
        writingApi.getSection(projectId, data.section_id).then(sectionData => {
            setEditorContent(sectionData.content);  // ← 编辑器显示内容
        });
    }
}
```

#### 19.5.2 autopilot_closed 事件处理

后台任务完成（或异常退出）时，channel 关闭：

```typescript
if (eventType === "autopilot_closed") {
    closedIntentional = true;
    eventSource.close();
    setRunning(false);
    setPhaseStatus("completed");
    fetchOutline(projectId);  // 最后一次刷新大纲
}
```

#### 19.5.3 useRef 解决闭包过期问题

由于 SSE `onmessage` 回调捕获了 `startAutoPilot` 创建时的 `activeNodeId` 闭包值（后续变化不可见），需要引入 `useRef` 保持引用最新：

```typescript
const activeNodeIdRef = useRef<string | null>(null);
useEffect(() => { activeNodeIdRef.current = activeNodeId; }, [activeNodeId]);
```

### 19.6 整改执行清单

| 编号 | 文件                                        | 改动                                                                                               | 类型    |
| ---- | ------------------------------------------- | -------------------------------------------------------------------------------------------------- | ------- |
| 1    | `pengen-application/src/autopilot/mod.rs` | 新增 `AutopilotEvent` 结构体 + `run_autopilot_loop()` + `run_writing_with_events()` 方法     | 🔴 核心 |
| 2    | `pengen-server/src/state.rs`              | `AppState` 新增 `autopilot_events: Arc<Mutex<HashMap<Uuid, broadcast::Sender>>>`               | 🔴 核心 |
| 3    | `pengen-server/src/handlers/writing.rs`   | `start_autopilot`: 创建 broadcast 通道 + `tokio::spawn` 后台任务                               | 🔴 核心 |
| 4    | `pengen-server/src/handlers/writing.rs`   | `autopilot_sse`: 订阅 broadcast 通道，`tokio::select!` 转发事件 + 心跳                         | 🔴 核心 |
| 5    | `frontend/src/pages/WritingWorkbench.tsx` | SSE `onmessage`: 处理 `section_complete`（刷新大纲 + 加载内容） + `autopilot_closed`（清理） | 🔴 核心 |
| 6    | `frontend/src/pages/WritingWorkbench.tsx` | 新增 `activeNodeIdRef` 解决闭包过期问题                                                          | 🟡 加固 |
| 7    | `frontend/src/pages/WritingWorkbench.tsx` | 引入 `writingApi` 模块                                                                           | 🟡 依赖 |

### 19.7 与 PlotPilot 对标总结

| 维度                   | PenGen v1.2.7（修复后）                                  | PlotPilot（墨枢）                        |
| ---------------------- | -------------------------------------------------------- | ---------------------------------------- |
| **后台执行**     | `tokio::spawn` + `broadcast` 通道                    | `AutopilotDaemon._run_loop()`          |
| **SSE 实时推流** | `tokio::select!` 事件 + 心跳                           | `queue.Queue` + `yield`              |
| **内容增量推送** | `section_complete` 事件 → 前端调用 `getSection` API | `chapter_chunk` 事件 → 直接推增量内容 |
| **阶段可视化**   | `phase_change` 事件 → 状态标签                        | `stage_change` 事件 → 进度条          |
| **断点续传**     | `save_checkpoint` → 支持                              | `checkpoint` → 支持                   |
| **流程结束通知** | `autopilot_closed` 事件                                | `complete` 事件                        |

> **后续优化方向**：参照 PlotPilot 的 `chapter_chunk` 设计，未来可以实现每收到一个 LLM token 就推送 `section_chunk` 事件，前端实现打字机效果，体验更流畅。

```

---

## 二十、v1.3.0 — 八项核心整改

### 20.1 概述

v1.2.7 解决了"自动驾驶无内容输出"问题（后台任务实际运行状态机），但暴露出八个新的结构化问题：

| 编号 | 问题                                       | 严重程度   | 对标 PlotPilot                        |
| ---- | ------------------------------------------ | ---------- | ------------------------------------- |
| P1   | 刷新网页按钮状态丢失 + 新内容不显示        | 🔴 致命    | SSE 断线重连 + session 状态恢复         |
| P2   | 大纲树不支持用户增删改                     | 🟠 功能缺失 | —                                     |
| P3   | 论点图谱完全未显示                         | 🟠 功能缺失 | `argument_claims` 表 → DAG 可视化     |
| P4   | 守护进程无智能阶段判断                     | 🟠 体验差   | `AutopilotDaemon._run_loop()` 有/无大纲判断 |
| P5   | 熔断保护不可见                             | 🟠 功能缺失 | `CircuitBreakerStatus.vue`（15s 轮询） |
| P6   | SSE 推流缺少 Token 统计 + 审阅结果         | 🟡 信息不足 | `chapter_chunk` + token/quality 字段 |
| P7   | 知识库无文件夹体系，多项目文件混杂         | 🔴 架构缺陷 | —                                     |
| P8   | 缺少"知识广场"统一资源链接入口             | 🟡 体验差   | `PromptPlazaFAB.vue` + `PromptPlaza.vue` |

### 20.2 P1：刷新网页后状态丢失

#### 20.2.1 根因分析

```

刷新前：
  React 内存: isRunning = true, phaseStatus = "writing"
  后端 DB: session.status = "Running"
  tokio 后台任务: 继续执行中

刷新后：
  React 重新挂载
  useAutopilotStore.isRunning → 初始值 false（Zustand 内存丢失）
  按钮显示 "启动自动驾驶" ❌ （实际后台还在跑）

  新导航到工作台 → SSE 重新连接
  → broadcast channel 只推送新事件
  → 之前写好的 section_complete 事件已消费，新连接收不到
  → content 字段虽然在 DB 中已存在，但前端没有主动检查

```

**双重问题**：
- **问题 A**：刷新后 `isRunning` 状态丢失，按钮变回"启动"
- **问题 B**：重连 SSE 后只收到新事件，已完成章节的 `content` 没有主动加载

#### 20.2.2 整改方案

**后端新增**：`GET /api/projects/{project_id}/autopilot/status` — 返回当前会话是否运行中

```rust
// 返回结构
pub struct AutopilotStatusResponse {
    pub is_running: bool,
    pub session: Option<AutopilotSession>,
}
```

**前端改造**：

```typescript
// WritingWorkbench.tsx — useEffect 入口
useEffect(() => {
    if (projectId) {
        fetchProject(projectId);
        fetchOutline(projectId);
        checkAutopilotStatus(projectId); // ← 新增：检查运行状态
    }
}, [projectId]);

// checkAutopilotStatus 实现
const checkAutopilotStatus = async (pid: string) => {
    const status = await autopilotApi.getAutopilotStatus(pid);
    if (status.is_running) {
        setRunning(true);
        setPhaseStatus(status.session.current_phase);
        reconnectSSE(pid); // 重新建立 SSE 连接
    }
};
```

**SSE 断线重连机制**（`reconnectSSE`）：

1. 创建新 `EventSource`
2. 监听 `section_complete` → 如果 `section_id === activeNodeIdRef.current`，主动调 `getSection` API 加载内容
3. 监听 `autopilot_closed` → 清理状态

**关键体验改进**：首次进入工作台时，如果节点有 `content` 字段，编辑器直接显示（而非空白）。

### 20.3 P2：大纲树 CRUD

#### 20.3.1 现状

- `PUT /api/projects/{id}/outline` 只能**整体替换**大纲（先全删后全建）
- 前端 `Tree` 组件仅显示，无交互编辑能力

#### 20.3.2 整改方案

**后端新增三个端点**：

| 端点                                                   | 方法   | 说明                         |
| ------------------------------------------------------ | ------ | ---------------------------- |
| `/api/projects/{pid}/outline/nodes`                  | POST   | 添加子节点（接收 parent_id） |
| `/api/projects/{pid}/outline/nodes/{node_id}`        | DELETE | 删除节点及其子节点           |
| `/api/projects/{pid}/outline/nodes/{node_id}/rename` | PUT    | 重命名节点                   |

**OutlineService 新增方法**：

```rust
impl OutlineService {
    pub async fn add_node(&self, project_id: &Uuid, parent_id: Option<Uuid>,
        title: &str, sort_order: i32) -> anyhow::Result<OutlineNode>;
  
    pub async fn delete_node_recursive(&self, node_id: &Uuid) -> anyhow::Result<()>;
  
    pub async fn rename_node(&self, node_id: &Uuid, new_title: &str) -> anyhow::Result<OutlineNode>;
}
```

**前端增强**：

| 功能       | 触发方式     | 行为                                 |
| ---------- | ------------ | ------------------------------------ |
| 添加子节点 | 右键菜单     | 弹出 Input → 输入标题 → POST 后端  |
| 重命名     | 双击节点标题 | 内联 Input → 回车确认 → PUT 后端   |
| 删除       | 右键菜单     | 确认弹窗 → DELETE 后端 + 刷新大纲树 |

### 20.4 P3：论点图谱显示

#### 20.4.1 现状

- 数据库有 `argument_claims` 表（id, project_id, section_id, claim, evidence, source_ref, verified）
- 自动驾驶生成时填充此表，但前端从未展示

#### 20.4.2 对标 PlotPilot DAG 设计

PlotPilot 的 DAG 是完整的有向无环图执行引擎，有 2000+ 行 Vue 组件。PenGen 的论点图谱本质上是简化版：`主张 → 论据 → 来源` 三元链。

#### 20.4.3 整改方案

**新增组件**：`frontend/src/components/workbench/ArgumentGraph.tsx`

**数据结构**：

```typescript
interface ArgumentClaim {
    id: string;
    section_id: string;
    claim: string;        // 主张
    evidence: string;     // 论据
    source_ref: string;   // 来源引用
    verified: boolean;
}
```

**可视化方案**（React + HTML/CSS 实现，不引入额外图库）：

```
┌─────────────────────────────────────────────┐
│  🧠 论点图谱                                │
│                                              │
│  主张: 深度学习在NLP中的优势                 │
│    │                                         │
│    ├─▶ 论据: BERT 在 11 项任务上刷新记录     │
│    │     └─ 来源: Devlin et al. 2019 [1]    │
│    │                                         │
│    ├─▶ 论据: 迁移学习减少标注依赖            │
│    │     └─ 来源: Howard & Ruder 2018 [2]   │
│    │                                         │
│    └─▶ 论据: 预训练+微调范式统一            │
│          └─ 来源: Peters et al. 2018 [3]    │
└─────────────────────────────────────────────┘
```

**后端 API**：复用已有的 `GET /api/projects/{pid}/citations`，新增按 section 过滤。

### 20.5 P4：自动驾驶智能阶段判断

#### 20.5.1 根因

当前 `run_autopilot_loop` 无条件执行 `run_outlining()`，即使项目已有人工大纲：

```rust
// 问题代码
let _ = event_tx.send(AutopilotEvent::phase_change("outlining", "开始生成大纲..."));
let nodes = self.run_outlining(&mut session, &title, discipline.as_deref()).await?;
// ↑ 无论大纲是否已存在，都调用 LLM 重新生成
```

#### 20.5.2 整改方案

在 `run_autopilot_loop` 入口处增加智能判断：

```rust
pub async fn run_autopilot_loop(...) {
    // ★ 智能判断：检查大纲是否已存在
    let existing_nodes = self.project_repo
        .find_outline_nodes(&project_id).await
        .unwrap_or_default();

    let nodes = if existing_nodes.is_empty() {
        // 无大纲 → LLM 生成
        let _ = event_tx.send(AutopilotEvent::phase_change(
            "outlining", "大纲为空，开始自动生成..."));
        self.run_outlining(&mut session, &title, discipline.as_deref()).await
    } else {
        // 已有大纲 → 跳过生成，直接进入写作
        let _ = event_tx.send(AutopilotEvent::phase_change(
            "writing", &format!("已有 {} 个大纲节点，跳过生成，直接进入逐节写作", 
                existing_nodes.len())));
        Ok(existing_nodes)
    };

    let nodes = match nodes { ... };
    // 后续写作阶段不变
    ...
}
```

**阶段跳过矩阵**：

| 当前大纲状态       | 行为                                  |
| ------------------ | ------------------------------------- |
| 空（0 节点）       | LLM 生成大纲 → 逐节写作 → 完成      |
| 有节点全部 Pending | 跳过生成 → 直接逐节写作 → 完成      |
| 部分 Done          | 跳过生成 → 跳过已完成节点 → 写剩余  |
| 全部 Done          | 跳过生成 + 跳过写作 → 直接 completed |

### 20.6 P5：熔断保护可视化

#### 20.6.1 对标 PlotPilot

PlotPilot 的 [CircuitBreakerStatus.vue](file:///d:/trae%20project/29agent/PlotPilot/frontend/src/components/autopilot/CircuitBreakerStatus.vue) 有：

- **状态指示器**：大环形图标（✓ 正常 / ⚠️ 熔断 / 🔄 半开）
- **错误计数器**：进度条显示当前连续错误 / 阈值
- **15 秒轮询**：`GET /api/v1/autopilot/{novel_id}/circuit-breaker`
- **自动停止**：连续错误达到阈值 → 自动挂起守护进程

#### 20.6.2 整改方案

**后端新增**：

- `AutopilotSession` 已有 `error_count: u32` 字段
- `MAX_ERROR_THRESHOLD = 5`（常量定义）
- 在 `run_writing_with_events` 中每节出错时检查 `error_count >= MAX_ERROR_THRESHOLD` → 自动暂停 + 广播 `circuit_breaker_open` 事件
- 新增 `GET /api/projects/{pid}/autopilot/circuit-breaker` 端点

**前端新增组件**：`frontend/src/components/workbench/CircuitBreakerStatus.tsx`

```
┌──────────────────────────────────────────┐
│  🔌 熔断保护               [正常 ✓]     │
│                                          │
│  连续错误达阈值自动挂起                   │
│                                          │
│       ┌──────┐                           │
│       │  ✓   │  系统运行正常              │
│       └──────┘  无异常错误                │
│                                          │
│  错误计数: ████░░░░░░ 2/5              │
│                                          │
│  最近错误:                               │
│  ┌────────────────────────────────────┐  │
│  │ 18:03 JSON 解析错误 (1.1.2)       │  │
│  └────────────────────────────────────┘  │
└──────────────────────────────────────────┘
```

**三种状态**：

| 状态      | 图标 | 标签   | 颜色 | 行为                   |
| --------- | ---- | ------ | ---- | ---------------------- |
| closed    | ✓   | 正常   | 绿色 | 正常生成               |
| half-open | 🔄   | 半开   | 橙色 | 允许一次请求测试恢复   |
| open      | ⚠️ | 已熔断 | 红色 | 停止生成，等待手动恢复 |

### 20.7 P6：SSE 实时推流增强

#### 20.7.1 现状

当前 SSE 事件只传递基础信息：`phase_change`、`section_progress`（仅 0 和 完成 两帧）、`section_complete`。

对比 PlotPilot 有的字段：

- **生成进度**：当前节字数 / 目标字数百分比
- **Token 消耗**：本次请求 Token in/out
- **当前阶段**：含子阶段（outline_planning / writing / review）
- **自动审阅结果**：每节质量评分 + 通过/不通过
- **总 Token 统计**：全项目累计 Token 消耗

#### 20.7.2 增强方案

**AutopilotEvent 新增字段**：

```rust
pub struct AutopilotEvent {
    pub event_type: String,
    pub message: String,
    pub data: serde_json::Value,
    pub timestamp: Option<String>,
    // ★ 新增
    pub tokens_consumed: Option<u64>,      // 本次操作消耗 Token
    pub total_tokens: Option<u64>,         // 总累计 Token
    pub review_score: Option<f32>,         // 审阅评分 (0-100)
    pub error_count: Option<u32>,          // 当前错误计数
    pub progress_percent: Option<f32>,     // 阶段进度百分比
}
```

**SSE 事件增强类型**：

| 事件类型             | 新增字段                                                  | 触发时机          |
| -------------------- | --------------------------------------------------------- | ----------------- |
| `token_usage`      | `tokens_consumed`, `total_tokens`                     | 每次 LLM 调用后   |
| `review_result`    | `review_score`, `passed`, `issues`                  | 每节审阅后        |
| `section_progress` | `current_words`, `target_words`, `progress_percent` | 写作中每 2 秒更新 |
| `circuit_breaker`  | `error_count`, `threshold`                            | 错误次数变化时    |

**前端 Token 面板**（写作工作台右栏新增）：

```
┌──────────────────────────────────────┐
│  💰 Token 消费                        │
│                                       │
│  本次消耗:  12,345 tokens             │
│  累计消耗:  98,765 tokens             │
│  ████████████░░░░░░ 65%              │
│                                       │
│  估算费用:  ¥0.47                     │
└──────────────────────────────────────┘
```

### 20.8 P7：知识库文件夹体系

#### 20.8.1 根因分析

**现状问题**：

```
知识库（扁平结构）:
├── paper_deep_learning.pdf      ← 计算机领域
├── paper_cell_biology.pdf       ← 生物领域
├── textbook_chapter1.docx       ← 教材
├── notes_material_science.txt   ← 材料领域
└── conference_2023.pdf          ← 未知领域

写 "深度学习" 论文时 → RAG 搜索可能命中 cell_biology 的内容 ❌
写 "细胞生物学" 论文时 → RAG 搜索可能命中 deep_learning 的内容 ❌
```

---

## 二十、v1.2.5 知识广场 no such table: project_knowledge_links Bug 排查与整改（2026-05-30）

### 17.1 现象

网页端进入知识广场页面，F12 Console 报错：

```
加载知识广场数据失败: Error: error returned from database: (code: 1) no such table: project_knowledge_links
```

调用链：`KnowledgePlaza.tsx:94` → `api/listProjectLinks` → `GET /api/projects/.../knowledge-links` → SQLite 查询 `SELECT * FROM project_knowledge_links` → **表不存在**。

### 17.2 镜像系统架构（迁移前后对比）

#### 迁移前（有缺陷）

```
服务器每次启动
  └─▶ run_migrations()
       ├─▶ 001_init.sql  ──▶ 全部语句 .ok() 吞错误
       ├─▶ 002_folders.sql ──▶ 全部语句 .ok() 吞错误
       └─▶ 003_style_prompt.sql ──▶ 全部语句 .ok() 吞错误
            │
            ├─▶ CREATE TABLE project_knowledge_links_v2  ← 第二次启动时"已存在"跳过
            ├─▶ INSERT INTO v2 FROM project_knowledge_links  ← 第二次启动时旧表已被删除，报错被吞
            ├─▶ DROP TABLE project_knowledge_links  ← 第二次启动时已被删除，报错被吞
            └─▶ RENAME v2 TO project_knowledge_links  ← 首次启动时失败（原因不明），卡在 v2 状态
```

**缺陷清单**：

| 缺陷               | 说明                                             |
| ------------------ | ------------------------------------------------ |
| 无版本追踪         | 每次启动全部重放所有迁移，不记录已执行状态       |
| .ok() 吞错误       | 所有 SQL 执行错误被静默忽略，无法感知失败        |
| DROP+RENAME 不幂等 | 多次执行会导致：删表 → 丢数据 → 重建空表       |
| 错误处理为零       | 首次 RENAME 失败后 v2 残留，后续启动永远无法恢复 |

#### 迁移后（修复）

```
服务器每次启动
  └─▶ run_migrations()
       ├─▶ CREATE TABLE IF NOT EXISTS _migrations  ← 迁移追踪表
       ├─▶ 读取已应用的迁移名 → HashSet{...}
       │
       └─▶ 遍历 [(001, sql), (002, sql), (003, sql)]
            ├─▶ 001: 未在 HashSet 中 → 执行 → INSERT INTO _migrations("001")  ← 仅执行一次
            ├─▶ 002: 未在 HashSet 中 → 执行 → INSERT INTO _migrations("002")
            └─▶ 003: 未在 HashSet 中
                   │
                   ├─▶ 安全检查：pragma_table_info 查询 resource_id 列
                   │    ├─▶ 列存在 → 标记已应用，跳过  ← 兼容手动修复的数据库
                   │    └─▶ 列不存在 → 执行迁移 + INSERT INTO _migrations("003")
                   │
                   └─▶ 迁移清单：
                        ① DROP TABLE IF EXISTS project_knowledge_links_v2  ← 清理残留
                        ② CREATE TABLE project_knowledge_links_new        ← 创建新表
                        ③ INSERT ... SELECT folder_id FROM old             ← 迁移数据
                        ④ DROP TABLE IF EXISTS project_knowledge_links     ← 删除旧表
                        ⑤ RENAME new → project_knowledge_links             ← 重命名
```

### 17.3 根因分析

#### 直接原因

`project_knowledge_links` 表不存在，存在的是中间产物 `project_knowledge_links_v2`。

通过直接查询 `pengen.db` 确认：

```
✅ project_knowledge_links_v2  — 存在（2 行数据）
❌ project_knowledge_links     — 不存在！
```

迁移 003 执行了第①②③步成功，第⑤步 `RENAME` 失败，导致 `v2` 表残留。

#### 深层原因

1. **镜像系统无版本追踪**：每次服务器启动都重放全部迁移。首次启动时 003 的 RENAME 因某种原因（可能是之前的 DROP TABLE 未完全释放锁）失败，v2 残留。后续启动时 003 重演：v2 早已存在(CREATE 跳过) → INSERT FROM 旧表(表不存在,报错被吞) → DROP 旧表(不存在,报错被吞) → RENAME(依旧失败)。
2. **`.ok()` 吞掉所有错误**：`connection.rs` 中的 `sqlx::query(trimmed).execute(pool).await.ok()` 将所有 SQL 执行错误静默忽略，任何失败都无法被感知。
3. **003 迁移的 DROP+RENAME 模式不幂等**：当 003 在已部分执行的环境中重放时，`INSERT...SELECT folder_id FROM project_knowledge_links` 因旧表已被删除而失败，后续 `DROP TABLE` 和 `RENAME` 继续失败，表永久停留在 v2 状态。

### 17.4 整改方案与实施

#### 修复 1：补丁当前破损数据库

确认服务器未运行后，手动执行：

```python
cursor.execute("ALTER TABLE project_knowledge_links_v2 RENAME TO project_knowledge_links")
```

执行结果：

```
✅ 已将 project_knowledge_links_v2 重命名为 project_knowledge_links
✅ project_knowledge_links 存在，2 行，列: [id, project_id, resource_id, resource_name, link_type, created_at]
```

#### 修复 2：接入镜像追踪表 `_migrations`

在 `connection.rs` 中新增镜像追踪机制：

| 变更                    | 说明                                                                                         |
| ----------------------- | -------------------------------------------------------------------------------------------- |
| 新增 `_migrations` 表 | `CREATE TABLE IF NOT EXISTS _migrations (name TEXT PRIMARY KEY, applied_at TEXT NOT NULL)` |
| 启动时读取已应用列表    | `SELECT name FROM _migrations` → `HashSet<String>`                                      |
| 跳过已应用迁移          | 遍历迁移时检查 HashSet，命中则跳过并记录 debug 日志                                          |
| 执行后记录              | `INSERT INTO _migrations (name, applied_at)` → 永久标记为已应用                           |

#### 修复 3：003 迁移幂等安全网

在 `run_migrations` 中为 003 添加特殊检查：

```rust
// 003 特殊检查：如果 project_knowledge_links 已是新格式（resource_id 列），跳过
if *name == "003_style_prompt" {
    let is_new_format = sqlx::query_scalar::<_, i64>(
        "SELECT COUNT(*) FROM pragma_table_info('project_knowledge_links') WHERE name='resource_id'"
    )
    .fetch_one(pool)
    .await
    .map(|c| c > 0)
    .unwrap_or(false);

    if is_new_format {
        // 直接标记为已应用
        ...
        continue;
    }
}
```

这样即使 `_migrations` 表中没有 003 记录（如本次手动修复后的数据库），也会通过列检测识别出新格式并跳过迁移。

#### 修复 4：重写 003_style_prompt.sql 为纯净幂等版本

```sql
-- 清理可能残留的中间表（上次崩溃中断的 v2）
DROP TABLE IF EXISTS project_knowledge_links_v2;

-- 创建新表（无 FK 到 knowledge_folders，支持任意资源 ID）
CREATE TABLE project_knowledge_links_new (...);

-- 从旧表迁移数据（如果旧表存在且有 folder_id 列）
INSERT OR REPLACE INTO project_knowledge_links_new (...)
SELECT ... FROM project_knowledge_links;

-- 删除旧表
DROP TABLE IF EXISTS project_knowledge_links;

-- 重命名
ALTER TABLE project_knowledge_links_new RENAME TO project_knowledge_links;
```

### 17.5 改后架构图

```
┌─────────────────────────────────────────────────────────────┐
│                   数据库迁移管理系统                          │
│                                                             │
│  ┌──────────────────┐                                       │
│  │  _migrations 表   │  ← 记录已执行的迁移名 + 执行时间      │
│  │  name  | applied_at│                                     │
│  └────────┬─────────┘                                       │
│           │ 启动时读取                                       │
│           ▼                                                 │
│  ┌────────────────────────────────────────────────────┐     │
│  │  run_migrations(pool)                              │     │
│  │                                                    │     │
│  │  ① CREATE TABLE IF NOT EXISTS _migrations         │     │
│  │  ② 已应用列表 → HashSet                            │     │
│  │  ③ for (name, sql) in migrations:                  │     │
│  │       ├─ HashSet.contains(name) → skip             │     │
│  │       ├─ name=="003" && pragma 检测 resource_id    │     │
│  │       │   → 列已存在 → skip                        │     │
│  │       ├─ 执行 SQL（.ok() 容忍幂等操作）             │     │
│  │       └─ INSERT INTO _migrations(name, now)        │     │
│  │  ④ 日志：已应用 X 个，新执行 Y 个，共 Z 个文件      │     │
│  └────────────────────────────────────────────────────┘     │
│                                                             │
│  迁移文件（按顺序，每个仅执行一次）：                          │
│  001_init.sql  → 核心表（projects, knowledge_documents, ...）│
│  002_folders.sql → 文件夹 + project_knowledge_links 初始创建│
│  003_style_prompt.sql → 扩展链接类型支持 style/prompt      │
└─────────────────────────────────────────────────────────────┘
```

### 17.6 改动清单

| 文件                                                                      | 改动类型 | 说明                                                               |
| ------------------------------------------------------------------------- | -------- | ------------------------------------------------------------------ |
| `pengen-infrastructure/src/persistence/connection.rs`                   | 架构重构 | 新增 `_migrations` 追踪表 + 迁移跳过逻辑 + 003 特殊安全检测      |
| `pengen-infrastructure/src/persistence/migrations/003_style_prompt.sql` | 重写     | 幂等化：先清理 v2 残留 → 创建 new → 迁移数据 → 删旧表 → 重命名 |
| `pengen.db`                                                             | 数据修复 | 手动 RENAME v2 → project_knowledge_links，恢复 2 行数据           |

### 17.7 经验教训

1. **迁移必须有版本追踪**：不要在每次启动时无条件重放所有 SQL。使用 `_migrations` 表或 sqlx migrate 宏确保每个迁移仅执行一次。
2. **不要吞错误**：`.ok()` 只应用于已知幂等场景（如 `ALTER TABLE ADD COLUMN IF NOT EXISTS`），核心操作必须使用 `?` 传播错误。
3. **DB 迁移需要幂等安全网**：即使有追踪表，也需要列级检测（`pragma_table_info`）作为最后防线，防止手动修复后的数据库被迁移脚本误伤。
4. **DROP+RENAME 模式很脆弱**：在 SQLite 中，最好使用纯 ALTER（ADD COLUMN / RENAME COLUMN）而非 DROP+RENAME 进行 schema 变更。

**架构缺陷**：

1. 知识库文件平铺，无目录隔离
2. 向量搜索在全局索引中执行，无关领域文件污染结果
3. 没有"文件夹 → 文件"的层级结构

#### 20.8.2 整改方案

**数据库新增**：`knowledge_folders` 表

```sql
CREATE TABLE knowledge_folders (
    id TEXT PRIMARY KEY,
    name TEXT NOT NULL,           -- 文件夹名称（用户自定义）
    parent_id TEXT,               -- 父文件夹（支持嵌套）
    sort_order INTEGER DEFAULT 0,
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL,
    FOREIGN KEY (parent_id) REFERENCES knowledge_folders(id)
);
```

`knowledge_documents` 表新增字段：`folder_id TEXT`

**新增 API**：

| 端点                                         | 方法   | 说明               |
| -------------------------------------------- | ------ | ------------------ |
| `/api/knowledge/folders`                   | GET    | 获取文件夹树       |
| `/api/knowledge/folders`                   | POST   | 创建文件夹         |
| `/api/knowledge/folders/{id}`              | DELETE | 删除文件夹         |
| `/api/knowledge/folders/{id}/rename`       | PUT    | 重命名             |
| `/api/knowledge/upload?folder_id=xxx`      | POST   | 上传文件到文件夹   |
| `/api/knowledge/documents?folder_id=xxx`   | GET    | 按文件夹过滤文档   |
| `/api/knowledge/search?folder_ids=xxx,yyy` | POST   | 在指定文件夹内搜索 |

**前端知识库页面改造**（两栏布局）：

```
┌───────────────────┬─────────────────────────────────────┐
│ 📂 文件夹          │  📄 文件列表                        │
│  [+ 新建文件夹]     [📤 上传文件到此文件夹                ]           │
│ ● 深度学习论文 (3)  │  paper_deep_learning.pdf    [删除]  │
│ ● 生物论文 (2)     │  paper_transformer_2017.pdf  [删除] │
│ ● 教材资料 (1)     │  paper_attention_2017.pdf    [删除] │
│ ● 未分类 (5)       │                                    │
└───────────────────┴─────────────────────────────────────┘
```

### 20.9 P8：知识广场 — 替换"质量监控"

#### 20.9.1 设计理念

对标 PlotPilot 的"提示词广场"（Prompt Plaza），PenGen 创建"知识广场"（Knowledge Plaza）作为**写作资源链接中心**。

"质量监控"功能已有专门的 `QualityDashboard.tsx` 页面（四宫格 ECharts），侧边栏的"质量监控"按钮应升级为"知识广场"。

#### 20.9.2 知识广场三层架构

```
知识广场（Knowledge Plaza）
├── 📚 知识库文件夹链接
│   ├── 选择知识库文件夹 → 链接到当前项目
│   ├── 一次链接，自动保存配置（写入 project_settings）
│   └── RAG 搜索自动限定在已链接的文件夹内
│
├── 🎨 写作风格绑定
│   ├── 学术论文 / 实验报告 / 综述 / 教材
│   ├── 每种风格绑定不同的系统提示词
│   └── 一键应用到当前项目
│
└── 📝 提示词模板
    ├── 大纲生成提示词模板
    ├── 章节写作提示词模板
    ├── 引用匹配提示词模板
    └── 审阅质量提示词模板
```

#### 20.9.3 知识广场数据模型

**`project_knowledge_links` 表**：

```sql
CREATE TABLE project_knowledge_links (
    id TEXT PRIMARY KEY,
    project_id TEXT NOT NULL,
    folder_id TEXT NOT NULL,       -- 链接的知识库文件夹
    created_at TEXT NOT NULL,
    FOREIGN KEY (project_id) REFERENCES projects(id),
    FOREIGN KEY (folder_id) REFERENCES knowledge_folders(id),
    UNIQUE(project_id, folder_id)
);
```

**链接配置前端交互流程**：

```
写作工作台 → 点击"知识广场"按钮 → Drawer 弹出
→ Tab 1: 📚 知识库文件夹
   ├── 显示所有文件夹（树形列表）
   ├── 已链接 → 绿色勾号 ✓
   ├── 未链接 → 点击即链接（自动保存，无需二次操作）
   └── 链接后 RAG 搜索自动限定在已选文件夹
→ Tab 2: 🎨 写作风格
   ├── 学术论文 / 综述 / 实验报告 等预设
   └── 可自定义编辑系统提示词
→ Tab 3: 📝 提示词模板
   └── 大纲/写作/引用/审阅 各类模板列表
```

#### 20.9.4 侧边栏改造

将 `StatsSidebar.tsx` 中"质量监控"按钮替换为"知识广场"：

```tsx
// 改造前
<Button icon={<LineChartOutlined />} onClick={() => navigate("/")}>
    质量监控
</Button>

// 改造后
<Button icon={<ReadOutlined />} onClick={() => setKnowledgePlazaOpen(true)}>
    知识广场
</Button>
```

新的"知识广场"Drawer 替代跳转到 `/quality-dashboard` 的行为，改为在当前页面弹出侧边 Drawer。

### 20.10 完整整改执行清单

#### 后端（Rust）— 全部已完成 ✅

| 编号 | 文件                                        | 改动                                                                                     | 状态 |
| ---- | ------------------------------------------- | ---------------------------------------------------------------------------------------- | ---- |
| B1   | `pengen-server/src/handlers/writing.rs`   | 新增 `check_autopilot_status` 端点（GET /autopilot/status）                            | ✅   |
| B2   | `pengen-server/src/models.rs`             | 新增 `AutopilotStatusResponse`                                                         | ✅   |
| B3   | `pengen-application/src/outline/mod.rs`   | 新增 `add_node` / `delete_node_recursive` / `rename_node`                          | ✅   |
| B4   | `pengen-server/src/handlers/writing.rs`   | 新增 3 个大纲 CRUD 端点                                                                  | ✅   |
| B5   | `pengen-server/src/handlers/writing.rs`   | 新增 `get_argument_claims` 端点（或复用 citations）                                    | ✅   |
| B6   | `pengen-application/src/autopilot/mod.rs` | `run_autopilot_loop` 增加智能阶段判断（有/无大纲）                                     | ✅   |
| B7   | `pengen-application/src/autopilot/mod.rs` | 新增熔断逻辑：错误阈值检查 +`circuit_breaker_open` 事件                                | ✅   |
| B8   | `pengen-server/src/handlers/writing.rs`   | 新增 `get_circuit_breaker` 端点                                                        | ✅   |
| B9   | `pengen-application/src/autopilot/mod.rs` | `AutopilotEvent` 新增 `tokens_consumed` / `total_tokens` / `review_score` 等字段 | ✅   |
| B10  | `pengen-application/src/autopilot/mod.rs` | 每节生成后广播 `token_usage` + `review_result` 事件                                  | ✅   |
| B11  | `pengen-domain/src/knowledge/entities.rs` | 新增 `KnowledgeFolder` 实体                                                            | ✅   |
| B12  | `pengen-domain/src/traits/repository.rs`  | `KnowledgeRepository` trait 新增文件夹相关方法                                         | ✅   |
| B13  | `pengen-infrastructure/src/persistence/`  | 新增 `knowledge_folders` 表迁移（002_folders.sql）+ 仓储实现                           | ✅   |
| B14  | `pengen-application/src/knowledge/mod.rs` | 新增文件夹 CRUD 方法 +`move_document_to_folder`                                        | ✅   |
| B15  | `pengen-server/src/handlers/knowledge.rs` | 新增文件夹 CRUD + 文件夹过滤上传/搜索端点                                                | ✅   |
| B16  | `pengen-domain/src/project/entities.rs`   | 新增 `ProjectKnowledgeLink` 实体 + `KnowledgeLinkType` 枚举                          | ✅   |
| B17  | `pengen-server/src/handlers/project.rs`   | 新增知识广场链接/取消链接端点                                                            | ✅   |

#### 前端（TypeScript/React）— 全部已完成 ✅

| 编号 | 文件                                                           | 改动                                                                      | 状态 |
| ---- | -------------------------------------------------------------- | ------------------------------------------------------------------------- | ---- |
| F1   | `frontend/src/pages/WritingWorkbench.tsx`                    | 新增 `checkAutopilotStatus` + SSE 断线重连 `reconnectSSE`             | ✅   |
| F2   | `frontend/src/pages/WritingWorkbench.tsx`                    | 大纲树右键菜单（添加子节点 / 删除 / 重命名）                              | ✅   |
| F3   | `frontend/src/pages/WritingWorkbench.tsx`                    | 双击节点标题内联重命名                                                    | ✅   |
| F4   | `frontend/src/api/autopilot.ts`                              | 新增 `getAutopilotStatus` API                                           | ✅   |
| F5   | `frontend/src/api/writing.ts`                                | 新增 `addOutlineNode` / `deleteOutlineNode` / `renameOutlineNode`   | ✅   |
| F6   | `frontend/src/components/ArgumentGraph.tsx`                  | **重建**：论点图谱 ECharts DAG 全局可视化组件（v1.4.5 重构）        | ✅   |
| F7   | `frontend/src/pages/WritingWorkbench.tsx`                    | 集成 ArgumentGraph 到编辑器下方                                           | ✅   |
| F8   | `frontend/src/components/workbench/CircuitBreakerStatus.tsx` | **新建**：熔断保护状态组件                                          | ✅   |
| F9   | `frontend/src/components/workbench/TokenPanel.tsx`           | **新建**：Token 消费统计面板（内联在写作工作台）                    | ✅   |
| F10  | `frontend/src/types/knowledge.ts`                            | 新增 FolderItem / ProjectLinkItem / CreateFolderInput 等类型              | ✅   |
| F11  | `frontend/src/api/knowledge.ts`                              | 新增文件夹 CRUD + 移动文档 API                                            | ✅   |
| F12  | `frontend/src/api/project.ts`                                | 新增 `listProjectLinks` / `createProjectLink` / `deleteProjectLink` | ✅   |
| F13  | `frontend/src/components/KnowledgePlaza.tsx`                 | **新建**：知识广场 Modal 组件（三 Tab：知识库/文风/提示词）         | ✅   |
| F14  | `frontend/src/components/sidebar/StatsSidebar.tsx`           | "质量监控" → "知识广场" 按钮替换 + useAppStore 全局状态                  | ✅   |
| F15  | `frontend/src/stores/useAppStore.ts`                         | 新增 `knowledgePlazaOpen` 状态                                          | ✅   |
| F16  | `frontend/src/components/layout/AppLayout.tsx`               | 集成 KnowledgePlaza Modal 为全局弹窗                                      | ✅   |

### 20.11 架构演进对比

| 维度                   | v1.2.7（修复前）               | v1.3.0（整改后）                                               | v1.4.0（当前）                                                          |
| ---------------------- | ------------------------------ | -------------------------------------------------------------- | ----------------------------------------------------------------------- |
| **刷新恢复**     | 状态丢失，按钮复位             | 自动检查后端会话状态 + 主动恢复 SSE 连接                       | ✅ 已实现                                                               |
| **大纲编辑**     | 只读 Tree                      | 完整 CRUD：添加子节点 / 删除 / 重命名                          | ✅ 已实现                                                               |
| **论点可视化**   | 无显示                         | `ArgumentGraph` 组件：主张→论据→来源 链式展示              | ✅ 已实现 → v1.4.5 重构为 ECharts DAG 全局视图                         |
| **智能判断**     | 无脑重新生成大纲               | 有/无大纲自动判断，跳过已完成阶段                              | ✅ 已实现                                                               |
| **熔断保护**     | error_count 仅记录，不触发动作 | 超阈值自动暂停 +`CircuitBreakerStatus` 可视化                | ✅ 已实现                                                               |
| **SSE 信息**     | 基础阶段事件                   | + Token 消耗统计 + 审阅评分 + 实时进度百分比                   | ✅ 已实现                                                               |
| **知识库文件夹** | 扁平文件列表，跨项目污染       | 用户自命名文件夹 + 文件归属 + 按文件夹过滤搜索                 | ✅ 已实现（knowledge_folders 表 + CRUD API + KnowledgeService）         |
| **知识广场**     | 无统一入口                     | 知识广场 Drawer：文件夹链接（自动保存配置）+ 风格 + 提示词模板 | ✅ 已实现（KnowledgePlaza 组件 + ProjectKnowledgeLink 实体 + 链接 API） |
| **侧边栏按钮**   | "质量监控" → 跳转首页         | "知识广场" → 全局 Drawer 弹出                                 | ✅ 已实现（useAppStore.knowledgePlazaOpen + AppLayout 集成）            |

### 20.12 v1.4.1 Bug 修复记录（2026-05-29）

#### Bug #1：大纲树右键菜单（添加子节点 / 重命名 / 删除）无反应

**根因**：`handleTreeMenuClick` 实现了增删改的全部逻辑（打开弹窗、调用 API、刷新大纲），但从未被接入到右键菜单回调链中。

* `outlineToTreeData` 的 `Dropdown.onClick` 调用的是 `onRightClick`（仅传 `nodeId` / `nodeTitle`，不传 `key`）
* `onRightClick` 被映射到 `handleRightClick` — 一个空函数，只写了注释"此处作为备用回调"
* `handleTreeMenuClick(key, nodeId, nodeTitle)` 在组件内定义完好，但没有任何地方调用它

**修复**（`frontend/src/pages/WritingWorkbench.tsx`）：

```
改造前：outlineToTreeData(nodes, setActiveNodeId, handleRightClick)
  Dropdown.onClick → onRightClick({ nodeId, nodeTitle })  // 不传 key
  handleRightClick → 空函数

改造后：outlineToTreeData(nodes, setActiveNodeId, handleTreeMenuClick)
  Dropdown.onClick → onMenuClick(key, nodeId, nodeTitle)  // 传递菜单项 key
  handleTreeMenuClick → add: 弹窗输入 → API → refresh
                        rename: 弹窗输入 → API → refresh
                        delete: Modal.confirm → API → refresh
```

#### Bug #2：点击已完成大纲节点，编辑器不显示内容 + 论点图谱空白

**根因 A（内容加载）**：`setActiveNodeId` 被调用后，没有一个 `useEffect` 去拉取章节内容。`editorContent` 仅在 SSE `section_complete` 事件中被动填充，刷新页面或直接点击历史节点时无内容。

**修复**：新增 `useEffect`，监听 `activeNodeId` 变化时主动调用 `writingApi.getSection()` 加载内容：

```tsx
useEffect(() => {
  if (!projectId || !activeNodeId) { setEditorContent(""); return; }
  const activeNode = nodes.find((n) => n.id === activeNodeId);
  if (activeNode?.status === "done" && activeNode.content) {
    setEditorContent(activeNode.content);          // 优先使用已缓存的 content
  } else {
    writingApi.getSection(projectId, activeNodeId)  // 否则调 API 获取
      .then((sd) => { if (sd?.content) setEditorContent(sd.content); })
      .catch(() => {});
  }
}, [activeNodeId, projectId, nodes]);
```

**根因 B（论点图谱）**：领域实体 `OutlineNode` 有 `argument_summary: Option<String>` 字段，但 `OutlineNodeResponse`（传输 DTO）遗漏了该字段，导致前端 `OutlineNode.argument_summary` 始终为 `undefined`，论点图谱永远显示"暂无论点数据"。

**修复**：

* `pengen-server/src/models.rs`：`OutlineNodeResponse` 新增 `pub argument_summary: Option<String>`
* `pengen-server/src/handlers/writing.rs`：6 处 `OutlineNodeResponse` 构造全部添加 `argument_summary: n.argument_summary.clone()`

---

### 20.13 v1.4.2 Bug 修复记录（2026-05-30）

#### Bug #3：大纲节点删除不生效（React 19 兼容性问题）

**现象**：右键大纲节点 → 删除 → 确认弹窗 → 点击"删除"按钮后无任何反应，无 API 请求发出，后端无日志。

**首次误判**：最初以为是数据刷新方式不一致（DELETE 响应 vs fetchOutline），修复后仍无效。

**真正根因**：项目使用 React 19.0.0 + Ant Design 5.22.0。Ant Design 5 官方只支持 React 16~18，控制台警告：

```
Warning: [antd: compatible] antd v5 support React is 16 ~ 18
```

React 19 移除了 `ReactDOM.render()` API。Ant Design 5 的 `Modal.confirm` 内部使用命令式渲染（通过 `ReactDOM.render` 或 `createRoot` 动态挂载），在 React 19 下 `onOk` 回调绑定失效——对话框能弹出显示，但点击"确定"按钮时 `onOk` 函数不会被调用。

**排查过程**：

1. 代码审查（路由、CORS、前端 API、Vite 代理）→ 全链路代码正确 ✅
2. 添加 `TraceLayer` 请求追踪中间件 → 后端零 DELETE 请求到达
3. 添加 `tracing::info!` handler 入口日志 → 未被触发
4. 添加 `console.log` 在 `onOk` 入口 → 未被触发
5. 浏览器 Console 只看到 `handleTreeMenuClick → setTimeout → Modal.confirm`，`onOk` 之后无任何日志 → **确认 `onOk` 未被调用**

**修复**：将命令式 `Modal.confirm({ onOk: ... })` 替换为受控 `<Modal>` 组件，走标准 React 渲染管线。

```
改造前（命令式，React 19 下 onOk 无效）：
  Modal.confirm({
    title: "确认删除",
    onOk: async () => { ... },
  });

改造后（受控组件）：
  // 状态
  const [deleteModalOpen, setDeleteModalOpen] = useState(false);
  const [deleteTarget, setDeleteTarget] = useState<{nodeId, nodeTitle} | null>(null);

  // 触发
  setDeleteTarget({ nodeId, nodeTitle });
  setDeleteModalOpen(true);

  // 组件
  <Modal
    title="确认删除"
    open={deleteModalOpen}
    onOk={handleDelete}
    onCancel={() => { setDeleteModalOpen(false); setDeleteTarget(null); }}
    okText="删除"
    okButtonProps={{ danger: true }}
  >
    <p>确定要删除"{deleteTarget?.nodeTitle}"及其子节点吗？</p>
  </Modal>
```

**额外收益**：`TraceLayer::new_for_http()` 已作为请求追踪中间件加入后端，未来排查问题可直接看到所有 HTTP 请求日志。

#### Bug #4：论点图谱对手动添加节点不展示

**现象**：手动添加（非 LLM 生成）的大纲节点，右侧"论点图谱"面板始终显示"暂无论点数据"。

**根因 A（v1.4.1 已部分修复）**：`OutlineNodeResponse` 已添加 `argument_summary` 字段，但 LLM 生成大纲时才填写该字段，手动添加的节点 `argument_summary` 始终为 `None`。

**根因 B（本次修复）**：前端 `ArgumentGraphView` 组件的渲染条件为 `activeNode.argument_summary` 必须为真值。对于手动添加后用户自行撰写内容的节点，虽有正文但无 `argument_summary`，图谱依然不显示。

**修复**（`frontend/src/pages/WritingWorkbench.tsx`）：

1. `ArgumentGraphView` 组件扩展：新增可选 `content` prop，支持从节点正文提取论据文本
2. 提取逻辑优先级：`argument_summary` → `content` → 空状态
3. 调用处改为始终渲染 `ArgumentGraphView`，传入 `summary` + `content` 双重数据源

```
改造前：
  {activeNode.argument_summary ? (
    <ArgumentGraphView title={...} summary={activeNode.argument_summary} />
  ) : (
    <Text type="secondary">暂无论点数据...</Text>
  )}

改造后：
  <ArgumentGraphView
    title={activeNode.title}
    summary={activeNode.argument_summary}
    content={activeNode.content}
  />
```

组件内部根据 `hasData` 判断：有数据 → 渲染 SVG 图谱，无数据 → 渲染空状态提示。

---

### 20.14 v1.4.3 Console 警告修复记录（2026-05-30）

v1.4.2 修复删除功能后，浏览器 Console 出现 4 条 Ant Design 5 警告。逐一分析与修复：

| # | 警告                                   | 严重度 | 处理                |
| - | -------------------------------------- | ------ | ------------------- |
| 1 | `bodyStyle` is deprecated            | 中     | ✅ 修复             |
| 2 | Spin `tip` only work in nest pattern | 低     | ✅ 修复             |
| 3 | antd v5 support React 16~18            | 低     | ⚠️ 忽略           |
| 4 | message static can not consume context | 高     | ✅ 修复（结构变更） |

#### 警告 1：bodyStyle deprecated → styles.body

**文件**：`frontend/src/components/KnowledgePlaza.tsx:L255`

**原因**：Ant Design 5 将 Modal 的 `bodyStyle` prop 废弃，迁移到 `styles.body`。

```
改造前：
  bodyStyle={{ maxHeight: "60vh", overflow: "auto" }}

改造后：
  styles={{ body: { maxHeight: "60vh", overflow: "auto" } }}
```

#### 警告 2：Spin tip 仅支持嵌套模式

**文件**：`frontend/src/pages/WritingWorkbench.tsx:L592`

**原因**：`<Spin tip="加载中…" />` 自闭合，Ant Design 5 要求 `tip` 必须在 Spin 包裹子元素时生效。

```
改造前（自闭合，tip 不生效）：
  <Spin tip="加载中…" />

改造后（嵌套子元素，tip 生效）：
  <Spin tip="加载中…">
    <div style={{ height: 40 }} />
  </Spin>
```

#### 警告 3：React 19 兼容性提示

**忽略理由**：项目使用 React 19.0.0 + Ant Design 5.22.0，Ant Design 5 官方仅支持 React 16~18。已在 v1.4.2 修复了关键问题（`Modal.confirm`），其余兼容性问题需等 Ant Design 官方支持 React 19。这是 Informational 级别提示，不影响功能。

#### 警告 4：message 静态方法无 Context

**文件**：`frontend/src/pages/WritingWorkbench.tsx`

**原因**：`import { message } from "antd"` 引入的是静态方法，无法访问 React Context（动态主题、locale 等）。Ant Design 5 推荐使用 `App.useApp()` hook 获取带 Context 的 `message` 实例。

**前置条件**：`App.tsx` 已包裹 `<AntApp>` 组件（[L67](file:///d:\trae project\29agent\PenGen\frontend\src\App.tsx#L67)），`App.useApp()` 可以正常获取 Context。

```
改造前：
  import { message, ... } from "antd";
  // 直接使用 message.success(...)

改造后：
  import { App, ... } from "antd";
  const { message } = App.useApp();
  // message.success(...) 行为不变，但有 Context
```

所有 `message.success()` / `message.error()` / `message.warning()` 调用无需修改，只需更换 `message` 来源。

**架构要点**：`App.useApp()` 必须在 `<AntApp>` 子组件内调用才能获取 Context。项目已有 `<AntApp>` 包裹层，满足条件。

---

### 20.15 v1.4.4 节点内容保存功能（2026-05-30）

**现象**：编辑器 `TextArea` 可以增删打字，但无法保存修改（无保存按钮，无自动保存，无 API 调用）。

**根因**：存在三个缺失环节：

| 环节           | 状态    | 说明                                              |
| -------------- | ------- | ------------------------------------------------- |
| 后端应用层     | ✅ 已有 | `WritingService::save_section_content()` 已实现 |
| 后端 HTTP 端点 | ❌ 缺失 | 没有 handler 暴露 API                             |
| 前端 API 层    | ❌ 缺失 | 没有调用 PUT 的函数                               |
| 前端 UI 触发   | ❌ 缺失 | 没有保存按钮或自动保存                            |

#### 方案设计

采用**自动保存 + 手动保存按钮 + 状态指示**三重机制：

- **自动保存**：用户停止输入 1.5 秒后自动调用保存 API，通过 `useRef` 计时器 + `clearTimeout` 实现防抖
- **手动保存**：右下角 `SaveOutlined` 图标按钮，立即触发保存
- **状态指示**：文字提示「已保存 / 保存中… / 保存失败」，颜色区分

#### 后端改动

**1. 请求模型**（`pengen-server/src/models.rs`）：

```rust
#[derive(Debug, Deserialize)]
pub struct SaveSectionRequest {
    pub content: String,
}
```

**2. Handler**（`pengen-server/src/handlers/writing.rs`）：

```rust
/// PUT /api/projects/{project_id}/sections/{section_id} — 保存章节内容
pub async fn save_section(
    State(state): State<AppState>,
    Path((project_id, section_id)): Path<(Uuid, Uuid)>,
    Json(req): Json<SaveSectionRequest>,
) -> Json<ApiResponse<()>> {
    match state.writing_service
        .save_section_content(&project_id, &section_id, req.content)
        .await
    {
        Ok(()) => Json(ApiResponse::ok(())),
        Err(e) => Json(ApiResponse { success: false, data: None, message: e.to_string() }),
    }
}
```

**3. 路由注册**（`pengen-server/src/lib.rs`）：

```
改造前：
  "/api/projects/{project_id}/sections/{section_id}"
  axum::routing::get(handlers::writing::get_section)

改造后：
  "/api/projects/{project_id}/sections/{section_id}"
  axum::routing::get(handlers::writing::get_section)
      .put(handlers::writing::save_section)
```

#### 前端改动

**1. API 函数**（`frontend/src/api/writing.ts`）：

```typescript
export async function saveSection(
  projectId: string,
  sectionId: string,
  content: string,
): Promise<void> {
  await api.put(`/projects/${projectId}/sections/${sectionId}`, { content });
}
```

**2. UI 核心逻辑**（`frontend/src/pages/WritingWorkbench.tsx`）：

```
状态：
  saveStatus: "idle" | "saving" | "saved" | "error"

Ref：
  saveTimerRef: ReturnType<typeof setTimeout>  // 防抖计时器
  editorContentRef: editorContent              // 闭包中读取最新值

handleSave:
  取 editorContentRef.current → 调 writingApi.saveSection → 更新 saveStatus

triggerAutoSave:
  重置计时器 → setSaveStatus("idle") → 1.5s 后调 handleSave

TextArea.onChange:
  更新 editorContent → 调 triggerAutoSave()

UI：
  saveStatus === "saved"  → 绿色 "已保存"
  saveStatus === "saving" → 灰色 "保存中…" + 按钮 loading
  saveStatus === "error"  → 红色 "保存失败"
```

**数据流**：

```
用户输入
  → setEditorContent + triggerAutoSave()
    → 1.5s 防抖 → handleSave()
      → writingApi.saveSection(projectId, nodeId, content)
        → PUT /api/projects/{pid}/sections/{nid}  { content }
          → WritingService::save_section_content()
            → project_repo.update_outline_node()
```

---

### 20.16 v1.4.5 论点图谱 DAG 重构（2026-05-30）

#### 问题诊断

旧论点图谱存在三个设计缺陷：

| 缺陷       | 现象                                 | 根因                                  |
| ---------- | ------------------------------------ | ------------------------------------- |
| 折叠隐藏   | 不展开 Collapse 就看不到图谱         | 包裹在 `<Collapse>` 中，默认折叠    |
| 单节点视图 | 只显示当前选中节点的论点             | 传入的是 `activeNode.title/summary` |
| 简陋 SVG   | 手工绘制 3 个方块 + 直线，毫无信息量 | 静态 SVG 不利用大纲树结构数据         |

#### 方案设计

**核心思路**：参考 PlotPilot 的 DAG 有向无环图设计理念，使用 ECharts Graph 图表类型渲染全局大纲结构，统筹显示整个作品的论证层次。

**设计决策**：

| 维度     | 旧方案                    | 新方案                                     |
| -------- | ------------------------- | ------------------------------------------ |
| 可见性   | Collapse 折叠（默认隐藏） | 始终可见，位于编辑器下方                   |
| 数据范围 | 单节点（activeNode）      | 全量大纲节点（flat list from store）       |
| 渲染引擎 | 手工 inline SVG           | ECharts Graph 力导向布局                   |
| 节点着色 | 固定四色                  | 按 status 映射：done=绿 writing=蓝 其他=灰 |
| 节点大小 | 固定                      | 按 word_count 动态缩放                     |
| 边       | 硬编码 3 条线             | parent_id → child.id，含箭头              |
| 交互     | 无                        | 拖拽、滚轮缩放、点击跳转                   |

#### 架构

**新组件**：`frontend/src/components/ArgumentGraph.tsx`

```
组件 Props:
  nodes: OutlineNode[]          ← 从 useOutlineStore 获取全量节点
  activeNodeId: string | null   ← 当前选中节点高亮
  onNodeClick: (id) => void     ← 点击图节点 → setActiveNodeId → 编辑器跳转

渲染流程:
  OutlineNode[] 
    → useMemo 构建 graphNodes (EChartsNodeData[]) + graphLinks (EChartsLink[])
    → 注入到 ECharts option.series[0].data / .links
    → <ReactEChartsCore> 渲染
    → 注册 click 事件 → onNodeClick 回调

状态映射:
  status → category index
    "done"    → 0 (绿色 #52c41a)  "已审阅"
    "writing" → 1 (蓝色 #1677ff)  "写作中"
    其他      → 2 (灰色 #bfbfbf)  "待写"

高亮逻辑:
  activeNodeId === node.id 
    → borderColor: #fa8c16, borderWidth: 3, shadowBlur: 12
```

#### ECharts 注册

```typescript
import { GraphChart } from "echarts/charts";
import { TooltipComponent, LegendComponent } from "echarts/components";
import { CanvasRenderer } from "echarts/renderers";

echarts.use([GraphChart, TooltipComponent, LegendComponent, CanvasRenderer]);
```

#### ECharts 选项核心配置

```typescript
{
  series: [{
    type: "graph",
    layout: "force",           // 力导向布局，自动排布节点
    roam: true,                // 鼠标滚轮缩放 + 拖拽平移
    draggable: true,           // 节点可拖拽
    force: {
      repulsion: 250,          // 节点斥力
      gravity: 0.05,           // 向心力
      edgeLength: [120, 250],  // 边长范围
    },
    edgeSymbol: ["none", "arrow"],  // 边末端箭头
    categories: [
      { name: "已审阅", itemStyle: { color: "#52c41a" } },
      { name: "写作中", itemStyle: { color: "#1677ff" } },
      { name: "待写", itemStyle: { color: "#bfbfbf" } },
    ],
    emphasis: {
      focus: "adjacency",      // hover 时高亮相邻节点和边
    },
  }],
}
```

#### WritingWorkbench.tsx 改动

| 改动        | 位置           | 说明                                                                          |
| ----------- | -------------- | ----------------------------------------------------------------------------- |
| 新增 import | 文件头         | `import ArgumentGraph from "../components/ArgumentGraph"`                   |
| 移除 import | antd imports   | 移除 `Collapse`（不再使用）                                                 |
| 替换 JSX    | 原 Collapse 区 | 改为 `<ArgumentGraph nodes={nodes} activeNodeId={...} onNodeClick={...} />` |
| 删除组件    | 文件尾         | 移除旧 inline `ArgumentGraphView`（60 行 SVG 组件）                         |

#### 交互说明

| 操作       | 效果                                                               |
| ---------- | ------------------------------------------------------------------ |
| 拖拽节点   | 移动单个节点位置                                                   |
| 滚轮       | 缩放整个图谱                                                       |
| 拖拽空白区 | 平移画布                                                           |
| 点击节点   | 跳转到对应大纲节点（编辑器显示内容）                               |
| hover 节点 | 高亮该节点及所有相邻节点和边，tooltip 显示：名称、状态、层级、字数 |

---

### 20.17 v1.4.6 DAG 核心论点提炼显示（2026-05-30）

#### 问题诊断

DAG 图谱只显示了节点标题，但没有展示节点内的核心论点内容：

| 缺陷       | 现象                                               | 根因                                                         |
| ---------- | -------------------------------------------------- | ------------------------------------------------------------ |
| 无论点展示 | 节点只有标题，看不出论证内容                       | `GraphNodeData` 没有 `claim` 字段，未从 content 提取论点 |
| 数据未利用 | `argument_summary` 和 `content` 已存在于数据中 | label/tooltip formatter 未使用这两个字段                     |

#### 方案设计

**客户端即时提取**：在 `ArgumentGraph` 组件的 `useMemo` 中，遍历每个节点时调用 `extractCoreClaim()` 函数，从节点数据中提炼核心论点，展示在节点标签和悬停提示中。

**提取优先策略**：

```
1. argument_summary（LLM 生成，优先级最高）
   ↓ 空
2. content 的第一句实质性句子（用户撰写内容，按句号/问号/感叹号/换行分割）
   ↓ 空
3. ""（无论点）
```

#### 改动

**仅修改 1 个文件**：`frontend/src/components/ArgumentGraph.tsx`

**1. 新增 `extractCoreClaim()` 函数**

```typescript
function extractCoreClaim(content: string | null, argumentSummary?: string): string {
  if (argumentSummary && argumentSummary.trim().length > 0) {
    return argumentSummary.trim();
  }
  if (content && content.trim().length > 0) {
    const sentences = content
      .split(/[。！？\.\!\?\n]/)
      .map((s) => s.trim())
      .filter((s) => s.length > 6);
    if (sentences.length > 0) {
      const claim = sentences[0];
      return claim.length > 30 ? claim.slice(0, 28) + "…" : claim;
    }
  }
  return "";
}
```

**2. `GraphNodeData` 新增 `claim` 字段**

```typescript
interface GraphNodeData {
  // ... 原有字段
  claim: string;  // 新增：核心论点文本
}
```

**3. 节点构建时萃取论点**

```typescript
const claim = extractCoreClaim(n.content, n.argument_summary);
```

**4. Label 展示模式**

```
无论点：
  [节点标题]

有论点：
  [节点标题]
  —前9字…
```

**5. Tooltip 展示**

```
h1. 节点标题
● 写作中 · 层级 2 · 230 字
💡 核心论点：量子计算在密码学中的应用前景非常广阔
```

**6. Emphasis hover 标签同样展示论点**（字号放大到 12px）

#### 展示效果对比

| 维度       | 改造前                          | 改造后                           |
| ---------- | ------------------------------- | -------------------------------- |
| 节点 label | 仅标题（≤8字截断）             | 标题 + 核心论点双行              |
| Tooltip    | 标题 + 状态 + 层级 + 字数       | + 💡核心论点行（有则显示）       |
| 数据源     | 不使用 content/argument_summary | argument_summary → content 首句 |
| 图谱高度   | 260px                           | 320px（容纳双行标签）            |

---

### 20.18 v1.4.7 知识库文件夹体系落地（2026-05-30）

#### 问题诊断

手册 v1.4.2 已规划文件夹体系方案（`knowledge_folders` 表 + 两栏 UI），后端已有文件夹 CRUD API 和 `knowledge_folders` 数据库表，但前端知识库页面仍是**平铺表格**，完全没有文件夹 UI：

| 缺陷             | 现象                               | 根因                                   |
| ---------------- | ---------------------------------- | -------------------------------------- |
| 无文件夹         | 知识库页面只显示平铺的文档表格     | `KnowledgeBase.tsx` 未使用文件夹 API |
| 上传无归属       | 上传文件无法指定文件夹             | `uploadDocument` 未传 `folder_id`  |
| 录入需手写路径   | 手动录入表单要求用户输入 file_path | 表单未自动生成路径                     |
| 文档数虚值       | 文件夹列表中文档数恒为 0           | handler 中 `document_count` 写死为 0 |
| 知识广场只能单点 | 链接/取消链接逐个操作              | 无多选 + 确认链接交互                  |

#### 整改方案

**全端闭环**：利用已有后端文件夹基础设施，补全 `folder_id` 透传链路 + 前端两栏 UI。

#### 架构与数据流

```
用户操作                        前端                      后端
───────                       ──────                    ──────
点击文件夹         →   loadDocs(folderId)    →   GET /knowledge/documents?folder_id=X
上传文件到文件夹   →   uploadDocument(f, id) →   POST /knowledge/upload?folder_id=X
手动录入到文件夹   →   addDocument({folder_id})→   POST /knowledge/documents (body含folder_id)
创建文件夹         →   createFolder(name)     →   POST /knowledge/folders
重命名/删除文件夹  →   renameFolder/deleteFolder → PUT/DELETE /knowledge/folders/:id
知识广场多选链接   →   applyLinks([ids])      →   POST /projects/:pid/links (逐个)
```

#### 改动文件清单

| 层       | 文件                                           | 改动内容                                                                                                                                                                                                      |
| -------- | ---------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Domain   | `pengen-application/src/knowledge/mod.rs`    | `add_document` 新增 `folder_id: Option<Uuid>` 参数                                                                                                                                                        |
| Server   | `pengen-server/src/models.rs`                | `AddDocumentRequest` / `DocumentResponse` 加 `folder_id`                                                                                                                                                |
| Server   | `pengen-server/src/handlers/knowledge.rs`    | 新增 `ListDocumentsQuery`/`UploadQuery`；`list_documents` 支持 `folder_id` 过滤；`upload_document` 接受 `folder_id` 查询参数；`add_document`/`list_folders` 透传 `folder_id` 并修复文档计数 |
| Frontend | `frontend/src/types/knowledge.ts`            | `DocumentItem` / `AddDocumentInput` 加 `folder_id?: string`                                                                                                                                             |
| Frontend | `frontend/src/api/knowledge.ts`              | `listDocuments(folderId?)` / `uploadDocument(file, folderId?)` / `addDocument` 支持 `folder_id`                                                                                                       |
| Frontend | `frontend/src/pages/KnowledgeBase.tsx`       | **完全重写**：两栏布局（左侧文件夹树 + 右侧文件列表）                                                                                                                                                   |
| Frontend | `frontend/src/components/KnowledgePlaza.tsx` | **多选链接**：Checkbox 多选 + 展开预览文件 + 确认链接按钮                                                                                                                                               |

#### 前端 KnowledgeBase.tsx 两栏布局

```
┌──────────────────┬──────────────────────────────────────────┐
│ 📂 文件夹         │ 📄 全部文档 (N 个文件)                    │
│                  │                                          │
│ [+ 新建文件夹]    │ [拖拽上传区域 — 上传到当前文件夹]          │
│ ──────────────── │ ─────────────────────────────────────── │
│ ■ 全部文档       │  文件名      类型   分块   索引     操作   │
│                  │  paper.pdf   PDF    12    ✓已索引  删除   │
│ ● 深度学习 (3) ✎ │  notes.txt   TXT     1    ✓已索引  删除   │
│ ● 生物论文 (2) ✎ │  ...                                      │
└──────────────────┴──────────────────────────────────────────┘
```

**交互能力**：

- 点击文件夹 → 右侧过滤显示此文件夹文件；上传/录入自动归属当前文件夹
- 文件夹 hover 显示 ✎（重命名，内联编辑）和 🗑（删除）
- "全部文档"入口：`folder_id=null` → 显示所有文件

#### 手动录入改进

| 改造点     | 改造前       | 改造后                                   |
| ---------- | ------------ | ---------------------------------------- |
| 默认类型   | 需从下拉选   | 默认 txt                                 |
| 自动后缀   | —           | 输入名称无 `.txt` → 自动追加 `.txt` |
| 路径       | 用户手动填写 | `knowledge/{时间戳}_{文件名}` 自动生成 |
| 文件夹归属 | 无           | 自动归档到当前选中文件夹（未选则未分类） |
| 占位提示   | "论文.pdf"   | "量子计算论文"（自动加 `.txt`后缀）    |

#### 知识广场多选链接

```
┌─────────────────────────────────────────────┐
│ ☑ 全选未链接     ✕ 取消勾选    [确认链接(2)]│
│ ───────────────────────────────────────────│
│ ☑ ▶ 深度学习论文 (3)                        │
│    └ paper_transformer.pdf  ✓已索引         │
│    └ paper_attention.pdf    ✓已索引         │
│ ☐ ▶ 生物论文 (2)                            │
│ ☑ ▶ 教材资料 (1)    已链接                  │
│ [取消链接]                                   │
└─────────────────────────────────────────────┘
```

**交互能力**：

- Checkbox 多选 → "确认链接" 批量操作 → 所选文件夹全部链接
- 已链接的文件夹 checkbox 置灰，"取消链接"按钮逐个取消
- ▶ 展开文件夹 → 实时加载内部文件列表（含索引进度标签）
- "全选未链接" 一键勾选所有未链接文件夹

---

### 20.19 v1.4.8 DOCX 上传解析修复（2026-05-30）

#### 问题诊断

txt/md/pdf 均可上传成功，但 **DOCX 文件上传失败**。排查全链路如下：

**数据流**：前端 `Dragger` → `uploadDocument()` → `POST /api/knowledge/upload` → handler 检测扩展名 `.docx` → `parse_docx_from_bytes` → `extract_docx_text` → `zip::ZipArchive::new(cursor)` → 读 `word/document.xml` → XML 状态机解析

**根因**：`extract_docx_text` 在两处**静默吞错**，任何 ZIP 解析错误都返回空字符串：

```rust
// 修复前 — 错误静默转换为空串
fn extract_docx_text(data: &[u8]) -> String {
    let mut archive = match zip::ZipArchive::new(cursor) {
        Ok(a) => a,
        Err(_) => return String::new(),  // ← 吞错，任何 ZIP 错误 → 空串
    };
    // ...
    let mut file = match archive.by_name("word/document.xml") {
        Ok(f) => f,
        Err(_) => return String::new(),  // ← 吞错，文件缺失 → 空串
    };
    let _ = file.read_to_string(&mut doc_xml);  // ← 吞错，读失败 → 空串
}
```

空串返回后，handler 的 `content.trim().is_empty()` 检查触发 → `"文件内容为空，请检查文件后重试。"` → **用户看到的就是"传不上去"**。

为什么 txt/pdf 能成功？因为它们走的解析路径不同：

- txt：`String::from_utf8` 直接可用
- pdf：`pdf_extract` 库正确抛错
- docx：手动 ZIP → 错误静默吞掉

#### 整改方案

`extract_docx_text` 改为返回 `anyhow::Result<String>`，所有错误用 `.context()` 标注，由 handler 层的 `"DOCX 解析失败: {e}"` 统一向用户展示。

额外改动：参数从 `&[u8]` 改为 `Vec<u8>`（owned），消除 `spawn_blocking` 闭包中的引用生命周期歧义。

#### 改动文件清单

| 文件                                          | 改动                                                                                                                                        |
| --------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------- |
| `pengen-infrastructure/src/parsers/docx.rs` | `extract_docx_text(data: Vec<u8>) -> anyhow::Result<String>`；三处错误路径全部使用 `.context()` 传播；`read_to_string` 返回值显式处理 |

#### 验证

- `cargo check -p pengen-infrastructure` ✅
- `cargo check` ✅（仅预存 warning）
- `npx tsc --noEmit` ✅

---

### 20.20 v1.4.9 Axum 请求体大小限制导致 DOCX 上传 500（2026-05-30）

#### 二次诊断

上一轮修复后 DOCX 仍上传失败，F12 Console 和终端出现两条关键线索：

| 错误                                                                   | 来源      | 含义                             |
| ---------------------------------------------------------------------- | --------- | -------------------------------- |
| `Failed to load resource: the server responded with a status of 500` | 浏览器    | 后端返回 500，不是业务 4xx       |
| `[vite] http proxy error: … Error: read ECONNRESET`                 | Vite 代理 | TCP 连接被后端**暴力断开** |

500 + ECONNRESET 组合 ≈ **后端 panic/abort**，不是正常的错误处理。

排查为什么**只有 DOCX 触发而 txt/md/pdf 不触发**：

| 文件类型                      | 平均大小          | Axum 默认 body_limit             |
| ----------------------------- | ----------------- | -------------------------------- |
| txt                           | < 500 KB          | 2 MB ✅                          |
| md                            | < 100 KB          | 2 MB ✅                          |
| pdf（测试用）                 | 通常 < 2 MB       | 2 MB ✅                          |
| **docx**（含格式/图片） | **2~10 MB** | 2 MB ❌ 超过 → 500 + ECONNRESET |

#### 根因

项目路由（[lib.rs:L17-L160](file:///d:/trae%20project/29agent/PenGen/pengen-server/src/lib.rs#L167)）未配置 `DefaultBodyLimit`，使用 Axum 默认值 **2 MB**。DOCX 文件只要超过 2 MB，`Multipart` 提取器读取超限 → Axum 直接 500 并关闭连接，vite 代理收到 ECONNRESET。

之所以不是 413（Payload Too Large），因为 `axum-extra` 的 `Multipart` 提取器在读取超出限制后未优雅处理，导致连接级异常。

#### 整改方案

在 router 链路最前面注入 `DefaultBodyLimit::max(50 * 1024 * 1024)`（50 MB），与前端 upload 提示的"单个文件不超过 50MB"一致。

#### 改动文件清单

| 文件                         | 改动                                                                                                          |
| ---------------------------- | ------------------------------------------------------------------------------------------------------------- |
| `pengen-server/src/lib.rs` | 新增 `use axum::extract::DefaultBodyLimit`；router 添加 `.layer(DefaultBodyLimit::max(50 * 1024 * 1024))` |

#### 验证

- `cargo check -p pengen-server` ✅
- `cargo check` ✅（仅预存 warning）

---

### 20.21 v1.4.10 React 19 兼容 — 前端 `message` 静态导入静默失效（2026-05-30）

#### 问题诊断

上一轮修复后，DOCX 上传不再 500（body limit 生效），但**仍然不上传**，且 **Console 无业务错误**，仅有 antd 兼容性 warnings：

| 报错                                                        | 含义                                                       |
| ----------------------------------------------------------- | ---------------------------------------------------------- |
| `[antd: message] Static function can not consume context` | 静态 `message.error()` 在 React 19 下无法消费 App 上下文 |
| `[antd: compatible] antd v5 support React is 16 ~ 18`     | React 19 + antd 5 兼容性边界                               |

**致命问题**：`import { message } from "antd"` 是**静态 API**。在 React 19 中，antd 5 的静态 `message` 方法**依赖于 React 18 的内部上下文机制**，切换到 React 19 后上下文链路断裂 → `message.error()` 静默失效：

```
后端返回 success:false → 拦截器调 message.error() → 不显示
→ 组件 catch 调 message.error() → 也不显示
→ 用户只能看到 Console 的 antd 兼容性 warning，看不到真正的错误内容
→ 表现为 "上传没反应"
```

**数据流全链路**：

```
用户拖入 .docx
  → handleUpload()
    → knowledgeApi.uploadDocument()
      → axios POST /api/knowledge/upload
        → handler → parse_docx_from_bytes → extract_docx_text → ZIP → XML
          → 成功/失败 → ApiResponse {success,message}
        ← 200 OK {success: false, message: "DOCX 解析失败: ..."}
      ← 拦截器检测 !success → message.error(...)  ← 这里静默失效
    ← catch → message.error(...)  ← 这里也静默失效
  → 用户：什么都没看到
```

#### 整改方案

1. **`api/index.ts`**：用模块级 ref 存储 `message` API，在 App 挂载后注入，拦截器通过 ref 调用
2. **`KnowledgeBase.tsx`**：`import { message }` → `import { App }` + `App.useApp().message`
3. **`AppSettingsModal.tsx`**：同上
4. 所有 `message.error/success/warning` 调用加上 `console.error` 兜底

#### 改动文件清单

| 文件                                         | 改动                                                                                                                                                           |
| -------------------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `api/index.ts`                             | 移除 `import { message }`；新增 `let globalMessageApi` + `export initGlobalMessageApi()`；拦截器改用 `globalMessageApi.error()` 否则 `console.error` |
| `App.tsx`                                  | 新增 `AppMessageInitializer` 子组件（`AntApp.useApp()` → `initGlobalMessageApi`）                                                                       |
| `pages/KnowledgeBase.tsx`                  | `import { message }` → `import { App }`；组件内 `const { message } = App.useApp()`；catch 块加 `console.error`                                        |
| `components/settings/AppSettingsModal.tsx` | 同上                                                                                                                                                           |

#### 验证

- `npx tsc --noEmit` ✅

---

### 20.22 v1.4.11 DOCX XML 状态机标签检测时机错误 — 根因修复（2026-05-30）

#### 问题诊断

上一轮修复后，前端 message 通知恢复正常，DOCX 上传时显示 **"文件内容为空，请检查文件后重试"**。

这说明 ZIP 解压和 XML 读取都成功了，但**文本提取结果为空**。精确定位到 `extract_docx_text` 的 XML 状态机：

**对比文档**：同目录的 `html.rs` 也在 `>` 处检测标签（正确），但 `docx.rs` 在 `<` 处检测（错误）：

```rust
// 修复前 — 在 '<' 处检测，但此时 tag_content 永远是空串
if ch == '<' {
    in_tag = true;
    if tag_content == "w:t" || tag_content.starts_with("w:t ") {
        in_wt = true;   // ← 永远不会执行！tag_content 是 ""
    }
    tag_content.clear();
}
```

**具体执行轨迹**（以 `<w:t>Hello</w:t>` 为例）：

| 字符  | 事件                      |    `tag_content`    |           `in_wt`           |
| ----- | ------------------------- | :-------------------: | :----------------------------: |
| `<` | `in_tag=true`，检查 w:t | `""`（空）→ 不匹配 |          `false` ❌          |
| `w` | 累积                      |        `"w"`        |                                |
| `:` | 累积                      |       `"w:"`       |                                |
| `t` | 累积                      |       `"w:t"`       |                                |
| `>` | `in_tag=false`，清除    |       →`""`       |  **仍为 `false`** ❌  |
| `H` | 文本字符                  |          —          | `false` → **丢弃** ❌ |

`in_wt` 始终为 `false` → 所有 `<w:t>` 内的文字被忽略 → 提取结果为空。

#### 整改方案

将所有标签检测从 `<` 处理块移到 `>` 处理块（此时 `tag_content` 包含完整标签名）。

#### 改动文件清单

| 文件                                          | 改动                                                                                           |
| --------------------------------------------- | ---------------------------------------------------------------------------------------------- |
| `pengen-infrastructure/src/parsers/docx.rs` | `ch == '<'` 块仅设 `in_tag = true`；`ch == '>'` 块中检测 w:t / /w:t / w:p / w:tab / w:br |

#### 验证

- `cargo check -p pengen-infrastructure` ✅

---

## 二十一、v1.5.0 作品导出功能实现（2026-05-30）

### 21.1 需求背景

自动驾驶完成第一课题后自动停止，用户实验非常好。但网页端缺少一个能**将整个作品导出为文件**的功能。用户需要把生成的内容导出为通用的 Markdown 格式，便于后续在不同平台（Word、LaTeX、博客等）继续编辑或发布。

### 21.2 架构设计

```
用户点击「导出」按钮
       │
       ▼
前端: WritingWorkbench.tsx
  projectApi.exportProject(projectId)
  → 创建隐藏 <a> 标签，href = /api/projects/{id}/export
  → 模拟点击触发浏览器下载
       │
       ▼ HTTP GET
后端: pengen-server/src/handlers/writing.rs::export_project
  ├─ ProjectService::get_project(&project_id)
  │    → 获取标题、摘要、关键词、学科、引用格式、字数
  ├─ OutlineService::get_outline(&project_id)
  │    → 获取所有大纲节点（按 sort_order 排序）
  ├─ 拼接 Markdown 文档:
  │    ├─ # 标题
  │    ├─ ## 摘要 + **关键词**
  │    ├─ 元信息行（学科领域、引用格式）
  │    ├─ 分隔线 ---
  │    ├─ 各章节 ##（跳过无内容的子节点）
  │    └─ 页脚统计（完成章节数/总数、目标字数/当前字数）
  └─ 返回 Response
       ├─ Content-Type: text/markdown; charset=utf-8
       └─ Content-Disposition: attachment; filename="{标题}.md"
       │
       ▼
浏览器自动下载 .md 文件
```

### 21.3 改动文件清单

| 编号 | 文件                                              | 改动                                                                     | 状态 |
| ---- | ------------------------------------------------- | ------------------------------------------------------------------------ | ---- |
| E1   | `pengen-server/src/handlers/writing.rs`         | 新增 `export_project` handler，组装 Markdown 并返回下载 Response       | ✅   |
| E2   | `pengen-server/src/lib.rs`                      | 注册路由 `GET /api/projects/{project_id}/export`                        | ✅   |
| E3   | `frontend/src/api/project.ts`                   | 新增 `exportProject(projectId)` 函数，通过 `<a>` 链接触发下载          | ✅   |
| E4   | `frontend/src/pages/WritingWorkbench.tsx`       | 工具栏新增「导出」按钮（DownloadOutlined 图标），disabled 当大纲为空    | ✅   |

### 21.4 核心代码

#### 后端 Handler（[writing.rs](file:///d:/trae%20project/29agent/PenGen/pengen-server/src/handlers/writing.rs)）

```rust
pub async fn export_project(
    State(state): State<AppState>,
    axum::extract::Path(project_id): axum::extract::Path<Uuid>,
) -> Response {
    // 1. 获取项目元数据
    let project = match state.project_service.get_project(&project_id).await {
        Ok(Some(p)) => p,
        _ => { /* 404 */ }
    };

    // 2. 获取大纲节点
    let nodes = state.outline_service.get_outline(&project_id).await.unwrap_or_default();
    let nodes_sorted: Vec<_> = { /* 按 sort_order 排序 */ };

    // 3. 拼接 Markdown
    let mut md = format!("# {}\n\n", project.title);
    // 摘要 + 关键词 + 元信息
    // 各章节（按层级生成 # 前缀）
    // 页脚统计

    // 4. 返回下载响应
    Response::builder()
        .header(header::CONTENT_TYPE, "text/markdown; charset=utf-8")
        .header(header::CONTENT_DISPOSITION,
            format!("attachment; filename=\"{}.md\"", safe_filename))
        .body(axum::body::Body::from(md))
        .unwrap()
}
```

#### 前端触发下载（[project.ts](file:///d:/trae%20project/29agent/PenGen/frontend/src/api/project.ts)）

```typescript
export function exportProject(projectId: string): void {
  const link = document.createElement("a");
  link.href = `/api/projects/${projectId}/export`;
  link.download = "";
  document.body.appendChild(link);
  link.click();
  document.body.removeChild(link);
}
```

#### 前端按钮（[WritingWorkbench.tsx](file:///d:/trae%20project/29agent/PenGen/frontend/src/pages/WritingWorkbench.tsx)）

工具栏中位于「启动自动驾驶」按钮右侧：

```tsx
<Tooltip title="导出为 Markdown 文件">
  <Button
    icon={<DownloadOutlined />}
    onClick={() => {
      if (projectId) {
        projectApi.exportProject(projectId);
        message.success("正在导出…");
      }
    }}
    disabled={nodes.length === 0}
  >
    导出
  </Button>
</Tooltip>
```

### 21.5 导出产物示例

```markdown
# 基于深度学习的医学影像分析综述

## 摘要

本论文系统综述了深度学习在医学影像分析中的最新进展...

**关键词**：深度学习；医学影像；CNN；Transformer

*学科领域：computer_science*
*引用格式：ieee*

---

## 第一章 引言

近年来，深度学习技术在医学影像分析领域取得了突破性进展...

## 第二章 文献综述

### 2.1 传统方法

早期的医学影像分析主要依赖手工特征提取...

### 2.2 深度学习方法

自 AlexNet 在 ImageNet 竞赛中取得突破以来...

---

*由 PenGen 自动生成 | 完成章节 2/6 | 目标字数 8000 | 当前字数 3200*
```

### 21.6 验证

- `cargo check -p pengen-server` ✅
- `cargo check` ✅（仅预存 warning）
- 前端 TypeScript 无编译错误 ✅

---

## 二十二、v1.5.1 导出下载失败 Bug 修复（2026-05-30）

### 22.1 现象

- 网页端点击「导出」按钮后，浏览器不触发下载
- 后端日志无任何异常（说明请求已到达后端并正常处理）
- 前端 Console 仅有 antd v5 兼容性 warning，无业务报错

### 22.2 根因分析

问题出在前端 `exportProject` 函数的下载触发机制。原实现使用原生 `<a>` 标签直链方式：

```typescript
// ❌ 旧实现 — 直链方式，浏览器兼容性差
export function exportProject(projectId: string): void {
  const link = document.createElement("a");
  link.href = `/api/projects/${projectId}/export`;
  link.download = "";       // 空字符串 → 浏览器行为不确定
  document.body.appendChild(link);
  link.click();
  document.body.removeChild(link);
}
```

**两个问题**：

| 问题 | 说明 |
|------|------|
| `download = ""` 不确定行为 | 不同浏览器对空 download 属性处理不一致：有的忽略 Content-Disposition 头，有的用 URL 末尾 `export` 做文件名导致不能正确下载 |
| 绕过 axios + Vite 代理 | 直链 `<a>` 标签导航经过 Vite 代理时，浏览器导航模式对 `Content-Disposition: attachment` 的处理不如 XHR/fetch 可靠 |

后端侧一切正常：`export_project` handler 正确返回了 `Content-Type: text/markdown` + `Content-Disposition: attachment`，但浏览器的纯导航模式未正确处理下载。

### 22.3 修复方案

改用 **axios + Blob URL** 模式（前端文件下载的标准做法）：

```
点击「导出」
  │
  ▼
axios.get(`/projects/{id}/export`, { responseType: "blob" })
  │  → 通过 Vite 代理 → 后端返回 Markdown 内容
  │  → axios 接收为 Blob（不触发拦截器错误检查，因为 Blob 无 "success" 属性）
  ▼
从 response.headers["content-disposition"] 提取文件名
  │
  ▼
new Blob([response.data], { type: "text/markdown" })
  │  → window.URL.createObjectURL(blob) → 生成临时 URL
  ▼
创建 <a href={blobUrl} download={filename}> 并 click()
  │  → Blob URL 在同源下，download 属性可靠生效
  ▼
revokeObjectURL 释放内存
```

### 22.4 关键改动

#### 前端 API（[project.ts](file:///d:/trae%20project/29agent/PenGen/frontend/src/api/project.ts)）

```typescript
// ✅ 新实现 — axios Blob 方式，兼容性可靠
export async function exportProject(projectId: string): Promise<void> {
  const response = await api.get(`/projects/${projectId}/export`, {
    responseType: "blob",
  });

  // 从 Content-Disposition 头提取服务端指定的文件名
  const disposition = response.headers["content-disposition"] as string | undefined;
  let filename = "export.md";
  if (disposition) {
    const match = disposition.match(/filename\*?=(?:UTF-8'')?"?([^";\s]+)"?/);
    if (match) {
      filename = decodeURIComponent(match[1]);
    }
  }

  const blob = new Blob([response.data], { type: "text/markdown;charset=utf-8" });
  const url = window.URL.createObjectURL(blob);

  const link = document.createElement("a");
  link.href = url;
  link.download = filename;
  document.body.appendChild(link);
  link.click();
  document.body.removeChild(link);

  window.URL.revokeObjectURL(url);
}
```

#### 按钮调用（[WritingWorkbench.tsx](file:///d:/trae%20project/29agent/PenGen/frontend/src/pages/WritingWorkbench.tsx)）

函数变为 `async`，增加 try/catch 错误提示：

```tsx
onClick={async () => {
  if (projectId) {
    try {
      await projectApi.exportProject(projectId);
      message.success("导出成功");
    } catch {
      message.error("导出失败，请重试");
    }
  }
}}
```

### 22.5 改动文件

| 编号 | 文件 | 改动 |
|------|------|------|
| F1 | `frontend/src/api/project.ts` | `exportProject` 改为 async，axios blob + Blob URL 方式，从 Content-Disposition 头提取文件名 |
| F2 | `frontend/src/pages/WritingWorkbench.tsx` | 导出按钮 onClick 改为 async，增加 try/catch 错误提示 |

### 22.6 验证

- 前端 TypeScript 无编译错误 ✅
- `Blob` 类型不会触发 axios 拦截器的 `"success" in data` 检查（Blob 无该属性，检查结果为 false，正常通过）✅

---

```

```
