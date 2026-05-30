-- ============================================
-- PenGen 数据库迁移 001_init
-- ============================================

-- 论文项目主表
CREATE TABLE IF NOT EXISTS projects (
    id TEXT PRIMARY KEY,
    title TEXT NOT NULL,
    abstract_text TEXT,
    keywords TEXT NOT NULL DEFAULT '[]',
    discipline TEXT,
    citation_style TEXT NOT NULL DEFAULT 'gb7714',
    target_word_count INTEGER NOT NULL DEFAULT 5000,
    current_word_count INTEGER NOT NULL DEFAULT 0,
    status TEXT NOT NULL DEFAULT 'drafting',
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL
);

-- 大纲树节点表（邻接表）
CREATE TABLE IF NOT EXISTS outline_nodes (
    id TEXT PRIMARY KEY,
    project_id TEXT NOT NULL REFERENCES projects(id) ON DELETE CASCADE,
    parent_id TEXT,
    title TEXT NOT NULL,
    level INTEGER NOT NULL CHECK(level BETWEEN 1 AND 5),
    argument_summary TEXT,
    estimated_citations INTEGER NOT NULL DEFAULT 0,
    sort_order INTEGER NOT NULL DEFAULT 0,
    status TEXT NOT NULL DEFAULT 'pending',
    content TEXT,
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL,
    FOREIGN KEY (parent_id) REFERENCES outline_nodes(id) ON DELETE SET NULL
);

-- 论点图谱三元组
CREATE TABLE IF NOT EXISTS argument_claims (
    id TEXT PRIMARY KEY,
    project_id TEXT NOT NULL REFERENCES projects(id) ON DELETE CASCADE,
    section_id TEXT NOT NULL REFERENCES outline_nodes(id) ON DELETE CASCADE,
    claim TEXT NOT NULL,
    evidence TEXT,
    source_ref TEXT,
    verified INTEGER NOT NULL DEFAULT 0,
    created_at TEXT NOT NULL
);

-- 知识文档注册表
CREATE TABLE IF NOT EXISTS knowledge_documents (
    id TEXT PRIMARY KEY,
    file_name TEXT NOT NULL,
    file_path TEXT NOT NULL,
    file_type TEXT NOT NULL,
    chunk_count INTEGER NOT NULL DEFAULT 0,
    indexed_at TEXT,
    metadata_json TEXT NOT NULL DEFAULT '{}',
    created_at TEXT NOT NULL
);

-- 知识文档分块表
CREATE TABLE IF NOT EXISTS knowledge_chunks (
    id TEXT PRIMARY KEY,
    document_id TEXT NOT NULL REFERENCES knowledge_documents(id) ON DELETE CASCADE,
    chunk_index INTEGER NOT NULL,
    content TEXT NOT NULL,
    token_count INTEGER NOT NULL DEFAULT 0,
    page_ref TEXT,
    lance_id TEXT,
    created_at TEXT NOT NULL
);

-- 引用注册表
CREATE TABLE IF NOT EXISTS citation_registry (
    id TEXT PRIMARY KEY,
    project_id TEXT NOT NULL REFERENCES projects(id) ON DELETE CASCADE,
    document_id TEXT,
    chunk_id TEXT,
    formatted_text TEXT NOT NULL DEFAULT '',
    authors TEXT NOT NULL DEFAULT '[]',
    year INTEGER,
    title TEXT,
    journal TEXT,
    doi TEXT,
    url TEXT,
    usage_count INTEGER NOT NULL DEFAULT 0,
    created_at TEXT NOT NULL
);

-- 自动驾驶会话表
CREATE TABLE IF NOT EXISTS autopilot_sessions (
    id TEXT PRIMARY KEY,
    project_id TEXT NOT NULL REFERENCES projects(id) ON DELETE CASCADE,
    status TEXT NOT NULL DEFAULT 'running',
    current_phase TEXT NOT NULL DEFAULT 'idle',
    current_section_id TEXT,
    token_used INTEGER NOT NULL DEFAULT 0,
    error_count INTEGER NOT NULL DEFAULT 0,
    checkpoint_data TEXT,
    started_at TEXT NOT NULL,
    updated_at TEXT NOT NULL
);

-- 生成日志表
CREATE TABLE IF NOT EXISTS generation_logs (
    id TEXT PRIMARY KEY,
    session_id TEXT NOT NULL REFERENCES autopilot_sessions(id) ON DELETE CASCADE,
    section_id TEXT,
    prompt_hash TEXT,
    model_name TEXT,
    tokens_in INTEGER NOT NULL DEFAULT 0,
    tokens_out INTEGER NOT NULL DEFAULT 0,
    latency_ms INTEGER NOT NULL DEFAULT 0,
    quality_score REAL,
    created_at TEXT NOT NULL
);

-- 索引
CREATE INDEX IF NOT EXISTS idx_outline_nodes_project ON outline_nodes(project_id);
CREATE INDEX IF NOT EXISTS idx_outline_nodes_parent ON outline_nodes(parent_id);
CREATE INDEX IF NOT EXISTS idx_argument_claims_project ON argument_claims(project_id);
CREATE INDEX IF NOT EXISTS idx_knowledge_chunks_document ON knowledge_chunks(document_id);
CREATE INDEX IF NOT EXISTS idx_citation_registry_project ON citation_registry(project_id);
CREATE INDEX IF NOT EXISTS idx_autopilot_sessions_project ON autopilot_sessions(project_id);

-- LLM 配置持久化表（全局单行）
CREATE TABLE IF NOT EXISTS llm_config (
    id TEXT PRIMARY KEY DEFAULT 'default',
    config_json TEXT NOT NULL DEFAULT '{}',
    updated_at TEXT NOT NULL
);