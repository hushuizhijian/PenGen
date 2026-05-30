import sqlite3

conn = sqlite3.connect('pengen.db')
cursor = conn.cursor()

# 列出所有表
cursor.execute("SELECT name FROM sqlite_master WHERE type='table' ORDER BY name")
tables = [r[0] for r in cursor.fetchall()]
print("=== 数据库中的表 ===")
for t in tables:
    print(f"  - {t}")

# 检查 project_knowledge_links_v2 是否存在
if 'project_knowledge_links_v2' in tables:
    cursor.execute("SELECT COUNT(*) FROM project_knowledge_links_v2")
    print(f"\nproject_knowledge_links_v2 行数: {cursor.fetchone()[0]}")

if 'project_knowledge_links' in tables:
    cursor.execute("SELECT COUNT(*) FROM project_knowledge_links")
    print(f"project_knowledge_links 行数: {cursor.fetchone()[0]}")
    cursor.execute("PRAGMA table_info(project_knowledge_links)")
    cols = [r[1] for r in cursor.fetchall()]
    print(f"project_knowledge_links 列: {cols}")

if 'knowledge_folders' in tables:
    cursor.execute("SELECT COUNT(*) FROM knowledge_folders")
    print(f"knowledge_folders 行数: {cursor.fetchone()[0]}")

conn.close()