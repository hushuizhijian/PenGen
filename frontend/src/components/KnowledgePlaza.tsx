import React, { useState, useEffect, useCallback } from "react";
import {
  Modal,
  List,
  Button,
  Tag,
  Empty,
  Typography,
  Space,
  Divider,
  Alert,
  Spin,
  Input,
  Checkbox,
  Card,
  App,
} from "antd";
import {
  FolderOutlined,
  LinkOutlined,
  DisconnectOutlined,
  ReadOutlined,
  BranchesOutlined,
  FormatPainterOutlined,
  PlusOutlined,
  FileTextOutlined,
  DownOutlined,
  RightOutlined,
} from "@ant-design/icons";
import * as knowledgeApi from "../api/knowledge";
import * as projectApi from "../api/project";
import type { FolderItem, ProjectLinkItem, DocumentItem, StyleTemplateItem, PromptTemplateItem } from "../types";

const { Text } = Typography;

interface KnowledgePlazaProps {
  open: boolean;
  onClose: () => void;
  projectId?: string;
}

export const KnowledgePlaza: React.FC<KnowledgePlazaProps> = ({ open, onClose, projectId }) => {
  const { message } = App.useApp();
  const [activeTab, setActiveTab] = useState<"knowledge" | "style" | "prompt">("knowledge");
  const [loading, setLoading] = useState(false);
  const [folders, setFolders] = useState<FolderItem[]>([]);
  const [links, setLinks] = useState<ProjectLinkItem[]>([]);
  const [newFolderName, setNewFolderName] = useState("");

  // 知识库状态
  const [selectedFolderIds, setSelectedFolderIds] = useState<Set<string>>(new Set());
  const [expandedFolderIds, setExpandedFolderIds] = useState<Set<string>>(new Set());
  const [folderFiles, setFolderFiles] = useState<Record<string, DocumentItem[]>>({});
  const [loadingFiles, setLoadingFiles] = useState<Set<string>>(new Set());

  // 文风模板状态
  const [styles, setStyles] = useState<StyleTemplateItem[]>([]);
  const [selectedStyleIds, setSelectedStyleIds] = useState<Set<string>>(new Set());

  // 写作提示词状态
  const [prompts, setPrompts] = useState<PromptTemplateItem[]>([]);
  const [selectedPromptIds, setSelectedPromptIds] = useState<Set<string>>(new Set());

  // 按 link_type 归类已链接的资源 ID
  const linkedResourceIds = useCallback(
    (linkType: string): Set<string> => {
      return new Set(
        links
          .filter((l) => l.link_type === linkType)
          .map((l) => l.resource_id),
      );
    },
    [links],
  );

  const fetchData = useCallback(async () => {
    if (!projectId) return;
    setLoading(true);
    try {
      const [folderList, linkList, styleList, promptList] = await Promise.all([
        knowledgeApi.listFolders(),
        projectApi.listProjectLinks(projectId),
        knowledgeApi.listStyles(),
        knowledgeApi.listPrompts(),
      ]);
      setFolders(folderList);
      setLinks(linkList);
      setStyles(styleList);
      setPrompts(promptList);
      setSelectedFolderIds(new Set());
      setSelectedStyleIds(new Set());
      setSelectedPromptIds(new Set());
    } catch (e) {
      console.error("加载知识广场数据失败:", e);
    } finally {
      setLoading(false);
    }
  }, [projectId]);

  useEffect(() => {
    if (open && projectId) {
      fetchData();
    }
  }, [open, projectId, fetchData]);

  const loadFolderFiles = useCallback(async (folderId: string) => {
    setLoadingFiles((prev) => new Set(prev).add(folderId));
    try {
      const docs = await knowledgeApi.listDocuments(folderId);
      setFolderFiles((prev) => ({ ...prev, [folderId]: docs }));
    } catch {
      message.error("加载文件列表失败");
    } finally {
      setLoadingFiles((prev) => {
        const next = new Set(prev);
        next.delete(folderId);
        return next;
      });
    }
  }, [message]);

  const toggleExpandFolder = useCallback(
    async (folderId: string) => {
      const isExpanded = expandedFolderIds.has(folderId);
      if (isExpanded) {
        setExpandedFolderIds((prev) => {
          const next = new Set(prev);
          next.delete(folderId);
          return next;
        });
      } else {
        setExpandedFolderIds((prev) => new Set(prev).add(folderId));
        if (!folderFiles[folderId]) {
          loadFolderFiles(folderId);
        }
      }
    },
    [expandedFolderIds, folderFiles, loadFolderFiles],
  );

  const toggleSelect = useCallback(
    (id: string, type: "knowledge" | "style" | "prompt") => {
      if (type === "knowledge") {
        setSelectedFolderIds((prev) => {
          const next = new Set(prev);
          next.has(id) ? next.delete(id) : next.add(id);
          return next;
        });
      } else if (type === "style") {
        setSelectedStyleIds((prev) => {
          const next = new Set(prev);
          next.has(id) ? next.delete(id) : next.add(id);
          return next;
        });
      } else {
        setSelectedPromptIds((prev) => {
          const next = new Set(prev);
          next.has(id) ? next.delete(id) : next.add(id);
          return next;
        });
      }
    },
    [],
  );

  const selectAll = useCallback(
    (type: "knowledge" | "style" | "prompt") => {
      const linked = linkedResourceIds(type);
      if (type === "knowledge") {
        const unlinked = folders.filter((f) => !linked.has(f.id)).map((f) => f.id);
        if (unlinked.length === 0) { message.info("所有资源已链接"); return; }
        setSelectedFolderIds(new Set(unlinked));
      } else if (type === "style") {
        const unlinked = styles.filter((s) => !linked.has(s.id)).map((s) => s.id);
        if (unlinked.length === 0) { message.info("所有资源已链接"); return; }
        setSelectedStyleIds(new Set(unlinked));
      } else {
        const unlinked = prompts.filter((p) => !linked.has(p.id)).map((p) => p.id);
        if (unlinked.length === 0) { message.info("所有资源已链接"); return; }
        setSelectedPromptIds(new Set(unlinked));
      }
    },
    [folders, styles, prompts, linkedResourceIds, message],
  );

  const clearSelection = useCallback(
    (type: "knowledge" | "style" | "prompt") => {
      if (type === "knowledge") setSelectedFolderIds(new Set());
      else if (type === "style") setSelectedStyleIds(new Set());
      else setSelectedPromptIds(new Set());
    },
    [],
  );

  const getSelectedCount = useCallback(
    (type: "knowledge" | "style" | "prompt"): number => {
      if (type === "knowledge") return selectedFolderIds.size;
      if (type === "style") return selectedStyleIds.size;
      return selectedPromptIds.size;
    },
    [selectedFolderIds, selectedStyleIds, selectedPromptIds],
  );

  const getResourceName = useCallback(
    (resourceId: string, linkType: string): string => {
      if (linkType === "knowledge") {
        return folders.find((f) => f.id === resourceId)?.name || resourceId;
      }
      if (linkType === "style") {
        return styles.find((s) => s.id === resourceId)?.name || resourceId;
      }
      return prompts.find((p) => p.id === resourceId)?.name || resourceId;
    },
    [folders, styles, prompts],
  );

  const applyLinks = useCallback(async () => {
    if (!projectId) return;
    const linkType = activeTab;
    const selectedSet = linkType === "knowledge" ? selectedFolderIds : linkType === "style" ? selectedStyleIds : selectedPromptIds;
    if (selectedSet.size === 0) {
      message.warning("请至少选择一项");
      return;
    }
    const linked = linkedResourceIds(linkType);
    let successCount = 0;
    for (const resourceId of selectedSet) {
      if (linked.has(resourceId)) continue;
      try {
        await projectApi.createProjectLink(projectId, {
          resource_id: resourceId,
          resource_name: getResourceName(resourceId, linkType),
          link_type: linkType,
        });
        successCount++;
      } catch {
        // skip errors for individual items
      }
    }
    if (successCount > 0) {
      message.success(`已链接 ${successCount} 项`);
      if (linkType === "knowledge") setSelectedFolderIds(new Set());
      else if (linkType === "style") setSelectedStyleIds(new Set());
      else setSelectedPromptIds(new Set());

      // 刷新链接列表
      try {
        const linkList = await projectApi.listProjectLinks(projectId);
        setLinks(linkList);
      } catch { /* skip */ }
    }
  }, [projectId, activeTab, selectedFolderIds, selectedStyleIds, selectedPromptIds, linkedResourceIds, getResourceName, message]);

  const handleUnlink = useCallback(
    async (resourceId: string, linkType: string) => {
      if (!projectId) return;
      const link = links.find((l) => l.resource_id === resourceId && l.link_type === linkType);
      if (!link) return;
      try {
        await projectApi.deleteProjectLink(projectId, link.id);
        setLinks((prev) => prev.filter((l) => l.id !== link.id));
        message.info(`已取消链接: ${getResourceName(resourceId, linkType)}`);
      } catch {
        message.error("取消链接失败");
      }
    },
    [projectId, links, getResourceName, message],
  );

  const handleCreateFolder = useCallback(async () => {
    if (!newFolderName.trim()) {
      message.warning("请输入文件夹名称");
      return;
    }
    try {
      const folder = await knowledgeApi.createFolder({ name: newFolderName.trim() });
      setFolders((prev) => [...prev, folder]);
      setNewFolderName("");
      message.success(`文件夹 "${folder.name}" 创建成功`);
    } catch {
      message.error("创建文件夹失败");
    }
  }, [newFolderName, message]);

  const tabConfig = [
    { key: "knowledge" as const, label: "知识库文件夹", icon: <FolderOutlined /> },
    { key: "style" as const, label: "文风模板", icon: <FormatPainterOutlined /> },
    { key: "prompt" as const, label: "写作提示词", icon: <BranchesOutlined /> },
  ];

  const renderLinkedTags = () => {
    if (links.length === 0) return null;
    const tagColors: Record<string, string> = { knowledge: "blue", style: "purple", prompt: "green" };
    const tagLabels: Record<string, string> = { knowledge: "知识库", style: "文风", prompt: "提示词" };
    return (
      <div style={{ marginBottom: 16 }}>
        <Text strong style={{ fontSize: 13 }}>当前项目已链接:</Text>
        <div style={{ marginTop: 8, display: "flex", flexWrap: "wrap", gap: 6 }}>
          {links.map((l) => (
            <Tag
              key={l.id}
              color={tagColors[l.link_type] || "blue"}
              closable
              onClose={() => handleUnlink(l.resource_id, l.link_type)}
            >
              [{tagLabels[l.link_type] || l.link_type}] {l.resource_name || getResourceName(l.resource_id, l.link_type)}
            </Tag>
          ))}
        </div>
        <Divider style={{ margin: "8px 0" }} />
      </div>
    );
  };

  const renderKnowledgeTab = () => {
    const linked = linkedResourceIds("knowledge");
    return (
      <>
        <div style={{ display: "flex", gap: 8, marginBottom: 12 }}>
          <Input
            placeholder="新建文件夹名称"
            value={newFolderName}
            onChange={(e) => setNewFolderName(e.target.value)}
            onPressEnter={handleCreateFolder}
            size="small"
            style={{ flex: 1 }}
          />
          <Button type="primary" icon={<PlusOutlined />} size="small" onClick={handleCreateFolder}>
            创建
          </Button>
        </div>

        <div style={{ display: "flex", gap: 8, marginBottom: 12 }}>
          <Button size="small" onClick={() => selectAll("knowledge")}>全选未链接</Button>
          <Button size="small" onClick={() => clearSelection("knowledge")} disabled={selectedFolderIds.size === 0}>
            取消勾选
          </Button>
          <Button
            type="primary"
            size="small"
            icon={<LinkOutlined />}
            onClick={applyLinks}
            disabled={selectedFolderIds.size === 0}
            style={{ marginLeft: "auto" }}
          >
            确认链接 ({selectedFolderIds.size})
          </Button>
        </div>

        {loading ? (
          <div style={{ textAlign: "center", padding: 32 }}><Spin /></div>
        ) : folders.length === 0 ? (
          <Empty description="暂无知识库文件夹，请先创建" image={Empty.PRESENTED_IMAGE_SIMPLE} style={{ marginTop: 24 }} />
        ) : (
          <div style={{ maxHeight: 320, overflow: "auto" }}>
            {folders.map((folder) => {
              const isLinked = linked.has(folder.id);
              const checked = selectedFolderIds.has(folder.id);
              const expanded = expandedFolderIds.has(folder.id);
              const files = folderFiles[folder.id];
              const isLoadingFiles = loadingFiles.has(folder.id);

              return (
                <div key={folder.id}>
                  <div
                    style={{
                      display: "flex",
                      alignItems: "center",
                      padding: "8px 0",
                      borderBottom: "1px solid #f5f5f5",
                      gap: 8,
                    }}
                  >
                    <Checkbox
                      checked={checked || isLinked}
                      disabled={isLinked}
                      onChange={() => !isLinked && toggleSelect(folder.id, "knowledge")}
                    />
                    <div
                      style={{ flex: 1, cursor: "pointer", display: "flex", alignItems: "center", gap: 8 }}
                      onClick={() => toggleExpandFolder(folder.id)}
                    >
                      {expanded ? <DownOutlined style={{ fontSize: 10, color: "#999" }} /> : <RightOutlined style={{ fontSize: 10, color: "#999" }} />}
                      <FolderOutlined style={{ color: isLinked ? "#1677ff" : "#999" }} />
                      <Text>{folder.name}</Text>
                      <Text type="secondary" style={{ fontSize: 11 }}>({folder.document_count})</Text>
                      {isLinked && <Tag color="success" style={{ fontSize: 10, lineHeight: "16px" }}>已链接</Tag>}
                    </div>
                    {isLinked && (
                      <Button
                        size="small"
                        danger
                        type="text"
                        icon={<DisconnectOutlined />}
                        onClick={() => handleUnlink(folder.id, "knowledge")}
                      />
                    )}
                  </div>
                  {expanded && (
                    <div style={{ paddingLeft: 40, paddingBottom: 4, backgroundColor: "#fafafa" }}>
                      {isLoadingFiles ? (
                        <div style={{ padding: "8px 0", textAlign: "center" }}><Spin size="small" /></div>
                      ) : files && files.length > 0 ? (
                        files.map((doc) => (
                          <div key={doc.id} style={{ padding: "4px 0", fontSize: 12, color: "#666", display: "flex", alignItems: "center", gap: 6 }}>
                            <FileTextOutlined style={{ fontSize: 12 }} />
                            <Text ellipsis style={{ flex: 1, fontSize: 12 }}>{doc.file_name}</Text>
                            {doc.indexed ? (
                              <Tag color="success" style={{ fontSize: 10, lineHeight: "16px" }}>已索引</Tag>
                            ) : (
                              <Tag color="warning" style={{ fontSize: 10, lineHeight: "16px" }}>未索引</Tag>
                            )}
                          </div>
                        ))
                      ) : (
                        <Text type="secondary" style={{ fontSize: 11, padding: "4px 0", display: "block" }}>暂无文件</Text>
                      )}
                    </div>
                  )}
                </div>
              );
            })}
          </div>
        )}
      </>
    );
  };

  const renderCardTab = (
    items: { id: string; name: string; description: string }[],
    linkType: "style" | "prompt",
    color: string,
  ) => {
    const linked = linkedResourceIds(linkType);
    const selectedSet = linkType === "style" ? selectedStyleIds : selectedPromptIds;
    const linkedLabel = linkType === "style" ? "文风模板" : "写作提示词";
    const itemsLabel = linkType === "style" ? "种文风模板" : "种写作提示词";

    if (loading) {
      return <div style={{ textAlign: "center", padding: 32 }}><Spin /></div>;
    }

    if (items.length === 0) {
      return <Empty description={`暂无${linkedLabel}`} image={Empty.PRESENTED_IMAGE_SIMPLE} style={{ marginTop: 24 }} />;
    }

    return (
      <>
        <div style={{ display: "flex", gap: 8, marginBottom: 12 }}>
          <Button size="small" onClick={() => selectAll(linkType)}>全选未链接</Button>
          <Button size="small" onClick={() => clearSelection(linkType)} disabled={selectedSet.size === 0}>
            取消勾选
          </Button>
          <Button
            type="primary"
            size="small"
            icon={<LinkOutlined />}
            onClick={applyLinks}
            disabled={selectedSet.size === 0}
            style={{ marginLeft: "auto" }}
          >
            确认链接 ({selectedSet.size})
          </Button>
        </div>

        <Text type="secondary" style={{ fontSize: 12, marginBottom: 8, display: "block" }}>
          共 {items.length} {itemsLabel}，勾选后点击「确认链接」即可关联到当前项目。同一项目可链接多个{linkedLabel}。
        </Text>

        <div style={{ maxHeight: 340, overflow: "auto" }}>
          <div
            style={{
              display: "grid",
              gridTemplateColumns: "repeat(auto-fill, minmax(200px, 1fr))",
              gap: 10,
            }}
          >
            {items.map((item) => {
              const isLinked = linked.has(item.id);
              const isSelected = selectedSet.has(item.id);

              return (
                <Card
                  key={item.id}
                  size="small"
                  hoverable
                  style={{
                    cursor: isLinked ? "default" : "pointer",
                    borderColor: isSelected ? color : isLinked ? `${color}40` : undefined,
                    backgroundColor: isSelected ? `${color}08` : isLinked ? `${color}05` : undefined,
                    opacity: isLinked ? 0.75 : 1,
                  }}
                  onClick={() => !isLinked && toggleSelect(item.id, linkType)}
                  bodyStyle={{ padding: "10px 12px" }}
                >
                  <div style={{ display: "flex", alignItems: "flex-start", gap: 8 }}>
                    <div style={{ flex: 1, minWidth: 0 }}>
                      <div style={{ display: "flex", alignItems: "center", gap: 6, marginBottom: 4 }}>
                        <Checkbox
                          checked={isSelected || isLinked}
                          disabled={isLinked}
                          style={{ marginRight: 0 }}
                        />
                        <Text strong style={{ fontSize: 13, lineHeight: "20px" }}>
                          {item.name}
                        </Text>
                      </div>
                      <Text
                        type="secondary"
                        style={{
                          fontSize: 11,
                          lineHeight: "16px",
                          display: "-webkit-box",
                          WebkitLineClamp: 2,
                          WebkitBoxOrient: "vertical",
                          overflow: "hidden",
                          marginLeft: 22,
                        }}
                      >
                        {item.description}
                      </Text>
                    </div>
                    {isLinked && (
                      <div style={{ display: "flex", alignItems: "center", gap: 4 }}>
                        <Tag color="success" style={{ fontSize: 10, lineHeight: "16px", margin: 0 }}>已链接</Tag>
                        <Button
                          size="small"
                          danger
                          type="text"
                          icon={<DisconnectOutlined />}
                          onClick={(e) => {
                            e.stopPropagation();
                            handleUnlink(item.id, linkType);
                          }}
                          style={{ minWidth: 24, padding: 0 }}
                        />
                      </div>
                    )}
                  </div>
                </Card>
              );
            })}
          </div>
        </div>
      </>
    );
  };

  return (
    <Modal
      title={
        <Space>
          <ReadOutlined />
          <span>知识广场</span>
        </Space>
      }
      open={open}
      onCancel={onClose}
      footer={null}
      width={720}
      styles={{ body: { maxHeight: "70vh", overflow: "auto" } }}
    >
      <Alert
        type="info"
        showIcon
        message="知识广场 — 多选链接中心"
        description="勾选知识库文件夹、文风模板或写作提示词，点击「确认链接」即可关联到当前项目。同一项目可链接多个资源，链接自动保存。"
        style={{ marginBottom: 16 }}
      />

      <div style={{ display: "flex", gap: 8, marginBottom: 16 }}>
        {tabConfig.map((tab) => (
          <Button
            key={tab.key}
            type={activeTab === tab.key ? "primary" : "default"}
            icon={tab.icon}
            size="small"
            onClick={() => {
              setActiveTab(tab.key);
              // 切换 tab 不清除选中状态，保留用户多选意愿
            }}
          >
            {tab.label}
          </Button>
        ))}
      </div>

      {renderLinkedTags()}

      <div>
        <Text strong style={{ fontSize: 13 }}>
          可用{tabConfig.find((t) => t.key === activeTab)?.label}：
        </Text>

        {activeTab === "knowledge" && renderKnowledgeTab()}
        {activeTab === "style" && renderCardTab(
          styles.map((s) => ({ id: s.id, name: s.name, description: s.description })),
          "style",
          "#722ed1",
        )}
        {activeTab === "prompt" && renderCardTab(
          prompts.map((p) => ({ id: p.id, name: p.name, description: p.description })),
          "prompt",
          "#52c41a",
        )}
      </div>
    </Modal>
  );
};

export default KnowledgePlaza;