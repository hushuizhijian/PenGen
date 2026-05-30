-- ============================================
-- PenGen 数据库迁移 002_folders
-- 知识库文件夹体系
-- ============================================

-- 知识库文件夹表
CREATE TABLE IF NOT EXISTS knowledge_folders (
    id TEXT PRIMARY KEY,
    name TEXT NOT NULL,
    parent_id TEXT,
    sort_order INTEGER NOT NULL DEFAULT 0,
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL,
    FOREIGN KEY (parent_id) REFERENCES knowledge_folders(id) ON DELETE SET NULL
);

-- knowledge_documents 新增文件夹归属字段
ALTER TABLE knowledge_documents ADD COLUMN folder_id TEXT REFERENCES knowledge_folders(id) ON DELETE SET NULL;

-- 项目-知识库文件夹链接表（知识广场）
CREATE TABLE IF NOT EXISTS project_knowledge_links (
    id TEXT PRIMARY KEY,
    project_id TEXT NOT NULL REFERENCES projects(id) ON DELETE CASCADE,
    folder_id TEXT NOT NULL REFERENCES knowledge_folders(id) ON DELETE CASCADE,
    link_type TEXT NOT NULL DEFAULT 'knowledge',
    created_at TEXT NOT NULL,
    UNIQUE(project_id, folder_id, link_type)
);