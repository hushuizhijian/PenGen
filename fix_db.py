import sqlite3

conn = sqlite3.connect('pengen.db')
cursor = conn.cursor()

# 步骤1: 修复中间状态 — 将残留的 v2 重命名为 project_knowledge_links
cursor.execute("SELECT name FROM sqlite_master WHERE type='table' AND name='project_knowledge_links_v2'")
if cursor.fetchone():
    cursor.execute("ALTER TABLE project_knowledge_links_v2 RENAME TO project_knowledge_links")
    print("✅ 已将 project_knowledge_links_v2 重命名为 project_knowledge_links")
else:
    print("project_knowledge_links_v2 已不存在")

# 验证最终状态
cursor.execute("SELECT name FROM sqlite_master WHERE type='table' AND name='project_knowledge_links'")
if cursor.fetchone():
    cursor.execute("SELECT COUNT(*) FROM project_knowledge_links")
    count = cursor.fetchone()[0]
    cursor.execute("PRAGMA table_info(project_knowledge_links)")
    cols = [r[1] for r in cursor.fetchall()]
    print(f"✅ project_knowledge_links 存在，{count} 行，列: {cols}")
else:
    print("❌ project_knowledge_links 仍然不存在")

conn.commit()
conn.close()