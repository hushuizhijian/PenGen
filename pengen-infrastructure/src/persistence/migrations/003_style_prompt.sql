-- ============================================
-- PenGen 数据库迁移 003_style_prompt
-- 文风模板 & 写作提示词 — 知识广场链接扩展
-- ============================================

-- 将 project_knowledge_links 从旧格式（folder_id + FK 约束）
-- 迁移到新格式（resource_id + resource_name，无 FK 约束）
-- 支持三种 link_type：knowledge / style / prompt

-- 清理可能残留的中间表（上次崩溃中断的 v2）
DROP TABLE IF EXISTS project_knowledge_links_v2;

-- 创建新表（无 FK 到 knowledge_folders，支持任意资源 ID）
CREATE TABLE project_knowledge_links_new (
    id TEXT PRIMARY KEY,
    project_id TEXT NOT NULL REFERENCES projects(id) ON DELETE CASCADE,
    resource_id TEXT NOT NULL,
    resource_name TEXT NOT NULL DEFAULT '',
    link_type TEXT NOT NULL DEFAULT 'knowledge',
    created_at TEXT NOT NULL,
    UNIQUE(project_id, resource_id, link_type)
);

-- 从旧表迁移数据（如果旧表存在且有 folder_id 列）
INSERT OR REPLACE INTO project_knowledge_links_new (id, project_id, resource_id, resource_name, link_type, created_at)
SELECT id, project_id, folder_id, '', link_type, created_at
FROM project_knowledge_links;

-- 删除旧表（含旧格式 folder_id + FK 约束）
DROP TABLE IF EXISTS project_knowledge_links;

-- 将新表重命名为目标表名
ALTER TABLE project_knowledge_links_new RENAME TO project_knowledge_links;