import React, { useEffect, useState, useCallback, useRef } from "react";
import { useParams } from "react-router-dom";
import {
  App,
  Button,
  Space,
  Spin,
  Tag,
  Empty,
  Typography,
  Tree,
  Input,
  Progress,
  Divider,
  Tooltip,
  Dropdown,
  Modal,
  Badge,
  Alert,
} from "antd";
import type { MenuProps } from "antd";
import {
  PlayCircleOutlined,
  FileTextOutlined,
  PauseCircleOutlined,
  ReloadOutlined,
  EditOutlined,
  ThunderboltOutlined,
  CheckCircleOutlined,
  ExclamationCircleOutlined,
  PlusOutlined,
  DeleteOutlined,
  NodeIndexOutlined,
  ReadOutlined,
  SafetyCertificateOutlined,
  DollarOutlined,
  ApartmentOutlined,
  SaveOutlined,
  DownloadOutlined,
} from "@ant-design/icons";
import type { DataNode } from "antd/es/tree";
import { useProjectStore } from "../stores/useProjectStore";
import { useOutlineStore } from "../stores/useOutlineStore";
import { useAutopilotStore } from "../stores/useAutopilotStore";
import * as projectApi from "../api/project";
import * as autopilotApi from "../api/autopilot";
import * as writingApi from "../api/writing";
import type { OutlineNode } from "../types";
import { LoadingSpinner } from "../components/common";
import { KnowledgePlaza } from "../components/KnowledgePlaza";
import ArgumentGraph from "../components/ArgumentGraph";

const { Title, Text } = Typography;
const { TextArea } = Input;

function outlineToTreeData(
  nodes: OutlineNode[],
  onSelect: (id: string) => void,
  onMenuClick: (key: string, nodeId: string, nodeTitle: string) => void,
): DataNode[] {
  const map = new Map<string, DataNode>();
  const roots: DataNode[] = [];

  nodes.forEach((n) => {
    const titleContent = (
      <Dropdown
        trigger={["contextMenu"]}
        menu={{
          items: [
            {
              key: "add",
              label: "添加子节点",
              icon: <PlusOutlined />,
            },
            {
              key: "rename",
              label: "重命名",
              icon: <EditOutlined />,
            },
            { type: "divider" },
            {
              key: "delete",
              label: "删除",
              icon: <DeleteOutlined />,
              danger: true,
            },
          ],
          onClick: ({ key }) => {
            onMenuClick(key, n.id, n.title);
          },
        }}
      >
        <span
          onClick={() => onSelect(n.id)}
          style={{ display: "flex", alignItems: "center", gap: 8 }}
        >
          <span style={{ flex: 1 }}>{n.title}</span>
          <Tag
            color={n.status === "done" ? "green" : n.status === "writing" ? "blue" : "default"}
            style={{ fontSize: 10, lineHeight: "16px" }}
          >
            {n.status === "done" ? "完成" : n.status === "writing" ? "写作中" : "待写"}
          </Tag>
        </span>
      </Dropdown>
    );

    map.set(n.id, {
      key: n.id,
      title: titleContent,
      isLeaf: !nodes.some((child) => child.parent_id === n.id),
    });
  });

  nodes.forEach((n) => {
    const node = map.get(n.id)!;
    if (n.parent_id && map.has(n.parent_id)) {
      const parent = map.get(n.parent_id)!;
      if (!parent.children) parent.children = [];
      parent.children.push(node);
    } else {
      roots.push(node);
    }
  });

  return roots;
}

const WritingWorkbench: React.FC = () => {
  const { projectId } = useParams<{ projectId: string }>();

  const currentProject = useProjectStore((s) => s.currentProject);
  const fetchProject = useProjectStore((s) => s.fetchProject);
  const projectLoading = useProjectStore((s) => s.loading);

  const nodes = useOutlineStore((s) => s.nodes);
  const fetchOutline = useOutlineStore((s) => s.fetchOutline);
  const generateOutline = useOutlineStore((s) => s.generateOutline);
  const outlineLoading = useOutlineStore((s) => s.loading);

  const isRunning = useAutopilotStore((s) => s.isRunning);
  const logs = useAutopilotStore((s) => s.logs);
  const setRunning = useAutopilotStore((s) => s.setRunning);
  const addLog = useAutopilotStore((s) => s.addLog);
  const clearLogs = useAutopilotStore((s) => s.clearLogs);

  const [activeNodeId, setActiveNodeId] = useState<string | null>(null);
  const [editorContent, setEditorContent] = useState("");
  const [phaseStatus, setPhaseStatus] = useState<string>("idle");
  const [tokenUsed, setTokenUsed] = useState(0);
  const [reviewScores, setReviewScores] = useState<Record<string, number>>({});
  const [circuitBreaker, setCircuitBreaker] = useState({ errorCount: 0, threshold: 5, isOpen: false });
  const [knowledgePlazaOpen, setKnowledgePlazaOpen] = useState(false);
  const [renameModalOpen, setRenameModalOpen] = useState(false);
  const [renameTarget, setRenameTarget] = useState<{ nodeId: string; nodeTitle: string } | null>(null);
  const [renameValue, setRenameValue] = useState("");
  const [addChildModalOpen, setAddChildModalOpen] = useState(false);
  const [addChildTarget, setAddChildTarget] = useState<string | null>(null);
  const [addChildValue, setAddChildValue] = useState("");
  const [deleteModalOpen, setDeleteModalOpen] = useState(false);
  const [deleteTarget, setDeleteTarget] = useState<{ nodeId: string; nodeTitle: string } | null>(null);
  const [saveStatus, setSaveStatus] = useState<"idle" | "saving" | "saved" | "error">("idle");

  const { message } = App.useApp();

  const activeNodeIdRef = useRef<string | null>(null);
  const sseRef = useRef<EventSource | null>(null);
  const saveTimerRef = useRef<ReturnType<typeof setTimeout> | null>(null);
  const editorContentRef = useRef(editorContent);

  useEffect(() => {
    activeNodeIdRef.current = activeNodeId;
  }, [activeNodeId]);

  useEffect(() => {
    editorContentRef.current = editorContent;
  }, [editorContent]);

  // 点击大纲节点时加载对应的章节内容
  useEffect(() => {
    if (!projectId || !activeNodeId) {
      setEditorContent("");
      setSaveStatus("idle");
      return;
    }
    const activeNode = nodes.find((n) => n.id === activeNodeId);
    if (activeNode?.status === "done" && activeNode.content) {
      setEditorContent(activeNode.content);
    } else {
      writingApi
        .getSection(projectId, activeNodeId)
        .then((sd) => {
          if (sd?.content) setEditorContent(sd.content);
        })
        .catch(() => {
          // 内容加载失败，编辑器保持空白
        });
    }
  }, [activeNodeId, projectId, nodes]);

  useEffect(() => {
    if (projectId) {
      fetchProject(projectId);
      fetchOutline(projectId);
      checkAndRestoreStatus();
    }
    return () => {
      if (sseRef.current) {
        sseRef.current.close();
        sseRef.current = null;
      }
      if (saveTimerRef.current) {
        clearTimeout(saveTimerRef.current);
        saveTimerRef.current = null;
      }
    };
  }, [projectId, fetchProject, fetchOutline]);

  const checkAndRestoreStatus = async () => {
    if (!projectId) return;
    try {
      const status = await projectApi.checkAutopilotStatus(projectId);
      if (status.status === "running") {
        setRunning(true);
        setPhaseStatus(status.current_phase);
        setTokenUsed(status.token_used);
        reconnectSSE();
      } else if (status.status === "completed") {
        setRunning(false);
        setPhaseStatus("completed");
        setTokenUsed(status.token_used);
      }
    } catch {
      // 忽略查询失败
    }

    try {
      const cb = await projectApi.getCircuitBreaker(projectId);
      setCircuitBreaker({ errorCount: cb.error_count, threshold: cb.threshold, isOpen: cb.is_open });
    } catch {
      // 忽略
    }
  };

  const reconnectSSE = () => {
    if (!projectId) return;
    if (sseRef.current) {
      sseRef.current.close();
    }

    const url = autopilotApi.getAutopilotStreamUrl(projectId);
    const eventSource = new EventSource(url);
    sseRef.current = eventSource;
    let closedIntentional = false;

    eventSource.onmessage = (event) => {
      try {
        const sseEvent = JSON.parse(event.data);
        const eventType = sseEvent.type || sseEvent.event_type;

        if (eventType === "heartbeat") return;

        if (eventType === "autopilot_closed") {
          addLog({ id: Date.now().toString(), timestamp: new Date().toISOString(), message: "自动驾驶任务已结束", level: "info" });
          closedIntentional = true;
          eventSource.close();
          setRunning(false);
          setPhaseStatus("completed");
          if (projectId) fetchOutline(projectId);
          return;
        }

        const data = sseEvent.data || {};

        if (eventType === "section_complete") {
          addLog({ id: Date.now().toString(), timestamp: new Date().toISOString(), message: `章节完成: ${data.section_title || ""}（${data.word_count || 0} 字）`, level: "info" });
          if (projectId) fetchOutline(projectId);
          const currentActiveId = activeNodeIdRef.current;
          if (currentActiveId && data.section_id === currentActiveId) {
            if (projectId) {
              writingApi.getSection(projectId, data.section_id).then((sd) => {
                if (sd?.content) setEditorContent(sd.content);
              }).catch(() => {});
            }
          }
          return;
        }

        if (eventType === "section_progress") {
          if (sseEvent.total_tokens != null) setTokenUsed(sseEvent.total_tokens);
          if (sseEvent.progress_percent != null && sseEvent.progress_percent > 0) {
            addLog({ id: Date.now().toString(), timestamp: new Date().toISOString(), message: `[总进度 ${sseEvent.progress_percent.toFixed(0)}%] ${data.section_title || ""}`, level: "info" });
          }
          return;
        }

        if (eventType === "phase_change") {
          addLog({ id: Date.now().toString(), timestamp: new Date().toISOString(), message: `阶段: ${data.phase || sseEvent.message || ""}`, level: "info" });
          setPhaseStatus(data.phase || "");
          if (data.phase === "completed") {
            setRunning(false);
            setPhaseStatus("completed");
            if (projectId) fetchOutline(projectId);
          }
          return;
        }

        if (eventType === "token_usage") {
          if (sseEvent.total_tokens != null) setTokenUsed(sseEvent.total_tokens);
          const consumed = sseEvent.tokens_consumed || 0;
          addLog({ id: Date.now().toString(), timestamp: new Date().toISOString(), message: `Token: ${data.section_title || ""} +${consumed} / 累计 ${sseEvent.total_tokens || 0}`, level: "info" });
          return;
        }

        if (eventType === "review_result") {
          const score = sseEvent.review_score != null ? sseEvent.review_score : (data.score || 0);
          if (data.section_title) setReviewScores((prev) => ({ ...prev, [data.section_title]: score }));
          const passed = data.passed ? "通过" : "需改进";
          addLog({ id: Date.now().toString(), timestamp: new Date().toISOString(), message: `审阅: ${data.section_title || ""} ${score}分 [${passed}]`, level: data.passed ? "info" : "warn" });
          return;
        }

        if (eventType === "circuit_breaker") {
          setCircuitBreaker({ errorCount: data.error_count || 0, threshold: data.threshold || 5, isOpen: data.is_open || false });
          addLog({ id: Date.now().toString(), timestamp: new Date().toISOString(), message: `熔断: ${data.error_count}/${data.threshold} ${data.is_open ? "(已触发)" : ""}`, level: data.is_open ? "error" : "warn" });
          if (data.is_open) {
            setRunning(false);
            setPhaseStatus("error");
          }
          return;
        }

        if (eventType === "error") {
          addLog({ id: Date.now().toString(), timestamp: new Date().toISOString(), message: `错误: ${data.message || sseEvent.message || ""}`, level: "error" });
          return;
        }

        addLog({ id: Date.now().toString(), timestamp: new Date().toISOString(), message: sseEvent.message || eventType, level: "info" });
      } catch {
        // 解析失败忽略
      }
    };

    eventSource.onerror = () => {
      if (closedIntentional) return;
      closedIntentional = true;
      eventSource.close();
      setRunning(false);
      setPhaseStatus("error");
      if (projectId) fetchOutline(projectId);
    };
  };

  const startAutoPilot = useCallback(async () => {
    if (!projectId) return;
    setRunning(true);
    clearLogs();
    setPhaseStatus("starting");
    setTokenUsed(0);
    setReviewScores({});
    setCircuitBreaker({ errorCount: 0, threshold: 5, isOpen: false });

    try {
      await projectApi.startAutopilot(projectId);
      reconnectSSE();
    } catch {
      message.error("启动自动驾驶失败");
      setRunning(false);
    }
  }, [projectId, setRunning, clearLogs]);

  const stopAutoPilot = useCallback(async () => {
    if (!projectId) return;
    try {
      await autopilotApi.pauseAutopilot(projectId);
      setRunning(false);
      setPhaseStatus("paused");
    } catch {
      message.error("暂停失败");
    }
  }, [projectId, setRunning]);

  const handleGenerateOutline = async () => {
    if (!projectId) return;
    try {
      await generateOutline(projectId);
      message.success("大纲生成完成");
    } catch {
      message.error("大纲生成失败");
    }
  };

  const handleTreeMenuClick = (key: string, nodeId: string, nodeTitle: string) => {
    if (key === "add") {
      setAddChildTarget(nodeId);
      setAddChildValue("");
      setAddChildModalOpen(true);
    } else if (key === "rename") {
      setRenameTarget({ nodeId, nodeTitle });
      setRenameValue(nodeTitle);
      setRenameModalOpen(true);
    } else if (key === "delete") {
      setDeleteTarget({ nodeId, nodeTitle });
      setDeleteModalOpen(true);
    }
  };

  const handleAddChild = async () => {
    if (!projectId || !addChildTarget || !addChildValue.trim()) return;
    try {
      await projectApi.addOutlineNode(projectId, addChildValue.trim(), addChildTarget);
      await fetchOutline(projectId);
      setAddChildModalOpen(false);
      setAddChildTarget(null);
      message.success("节点已添加");
    } catch {
      message.error("添加失败");
    }
  };

  const handleRename = async () => {
    if (!projectId || !renameTarget || !renameValue.trim()) return;
    try {
      await projectApi.renameOutlineNode(projectId, renameTarget.nodeId, renameValue.trim());
      await fetchOutline(projectId);
      setRenameModalOpen(false);
      setRenameTarget(null);
      message.success("重命名成功");
    } catch {
      message.error("重命名失败");
    }
  };

  const handleDelete = async () => {
    if (!projectId || !deleteTarget) return;
    try {
      await projectApi.deleteOutlineNode(projectId, deleteTarget.nodeId);
      await fetchOutline(projectId);
      setDeleteModalOpen(false);
      setDeleteTarget(null);
      message.success("已删除");
    } catch {
      message.error("删除失败");
    }
  };

  const handleSave = useCallback(async () => {
    if (!projectId || !activeNodeId) return;
    const content = editorContentRef.current;
    setSaveStatus("saving");
    try {
      await writingApi.saveSection(projectId, activeNodeId, content);
      setSaveStatus("saved");
    } catch {
      setSaveStatus("error");
    }
  }, [projectId, activeNodeId]);

  const triggerAutoSave = useCallback(() => {
    if (saveTimerRef.current) {
      clearTimeout(saveTimerRef.current);
    }
    setSaveStatus("idle");
    saveTimerRef.current = setTimeout(() => {
      handleSave();
    }, 1500);
  }, [handleSave]);

  const handleAddRootNode = async () => {
    if (!projectId) return;
    const title = window.prompt("请输入节点标题:");
    if (!title?.trim()) return;
    try {
      await projectApi.addOutlineNode(projectId, title.trim());
      await fetchOutline(projectId);
      message.success("节点已添加");
    } catch {
      message.error("添加失败");
    }
  };

  if (projectLoading) {
    return <LoadingSpinner tip="加载项目中…" />;
  }

  if (!currentProject) {
    return (
      <Empty description="项目不存在">
        <Button type="primary" onClick={() => window.history.back()}>返回</Button>
      </Empty>
    );
  }

  const treeData = outlineToTreeData(nodes, setActiveNodeId, handleTreeMenuClick);
  const activeNode = nodes.find((n) => n.id === activeNodeId) ?? null;
  const completedCount = nodes.filter((n) => n.status === "done").length;
  const totalCount = nodes.length;
  const progressPercent = totalCount > 0 ? Math.round((completedCount / totalCount) * 100) : 0;

  const costEstimate = tokenUsed > 0
    ? `约 ¥${((tokenUsed / 1_000_000) * 2).toFixed(2)}（按 deepseek 价格估算）`
    : "--";

  return (
    <div style={{ display: "flex", flexDirection: "column", height: "calc(100vh - 104px)" }}>
      {/* 熔断警告横幅 */}
      {circuitBreaker.isOpen && (
        <Alert
          type="error"
          showIcon
          icon={<ExclamationCircleOutlined />}
          message={`熔断器已触发: ${circuitBreaker.errorCount}/${circuitBreaker.threshold} 连续错误，自动驾驶已暂停`}
          banner
          closable
          style={{ marginBottom: 8 }}
        />
      )}
      {circuitBreaker.errorCount > 0 && !circuitBreaker.isOpen && (
        <Alert
          type="warning"
          showIcon
          message={`错误计数: ${circuitBreaker.errorCount}/${circuitBreaker.threshold}`}
          banner
          closable
          style={{ marginBottom: 8 }}
        />
      )}

      {/* 顶部工具栏 */}
      <div
        style={{
          display: "flex",
          justifyContent: "space-between",
          alignItems: "center",
          marginBottom: 16,
          padding: "12px 16px",
          background: "#fff",
          borderRadius: 8,
          border: "1px solid #f0f0f0",
          flexWrap: "wrap",
          gap: 8,
        }}
      >
        <div style={{ display: "flex", alignItems: "center", gap: 12 }}>
          <Title level={4} style={{ margin: 0 }}>{currentProject.title}</Title>
          <Tag color="blue">{currentProject.discipline || "未分类"}</Tag>
          <Tag>{currentProject.citation_style}</Tag>
        </div>
        <Space wrap>
          {phaseStatus !== "idle" && phaseStatus !== "completed" && (
            <Tag
              color={
                phaseStatus === "error" || circuitBreaker.isOpen
                  ? "red"
                  : phaseStatus === "paused"
                    ? "orange"
                    : "processing"
              }
            >
              {circuitBreaker.isOpen
                ? "熔断"
                : phaseStatus === "error"
                  ? "出错"
                  : phaseStatus === "paused"
                    ? "暂停"
                    : phaseStatus === "starting"
                      ? "启动中"
                      : "运行中"}
            </Tag>
          )}
          {phaseStatus === "completed" && <Tag color="success">完成</Tag>}

          <Button icon={<ReloadOutlined />} onClick={handleGenerateOutline} loading={outlineLoading}>
            生成大纲
          </Button>
          {isRunning ? (
            <Button danger icon={<PauseCircleOutlined />} onClick={stopAutoPilot}>
              暂停
            </Button>
          ) : (
            <Button
              type="primary"
              icon={<ThunderboltOutlined />}
              onClick={startAutoPilot}
              disabled={nodes.length === 0}
            >
              启动自动驾驶
            </Button>
          )}
          <Tooltip title="导出为 Markdown 文件">
            <Button
              icon={<DownloadOutlined />}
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
              disabled={nodes.length === 0}
            >
              导出
            </Button>
          </Tooltip>
        </Space>
      </div>

      {/* 三栏内容区 */}
      <div
        style={{
          flex: 1,
          display: "grid",
          gridTemplateColumns: "280px 1fr 280px",
          gap: 16,
          overflow: "hidden",
        }}
      >
        {/* 左栏：大纲树 */}
        <div
          style={{
            background: "#fff",
            borderRadius: 8,
            padding: 16,
            border: "1px solid #f0f0f0",
            overflow: "auto",
            display: "flex",
            flexDirection: "column",
          }}
        >
          <div
            style={{
              display: "flex",
              alignItems: "center",
              justifyContent: "space-between",
              marginBottom: 12,
              fontWeight: 600,
            }}
          >
            <span><FileTextOutlined style={{ marginRight: 6 }} />论文大纲</span>
            <Tooltip title="添加一级节点">
              <Button size="small" type="text" icon={<PlusOutlined />} onClick={handleAddRootNode} />
            </Tooltip>
          </div>
          {outlineLoading ? (
            <Spin tip="加载中…">
              <div style={{ height: 40 }} />
            </Spin>
          ) : nodes.length === 0 ? (
            <Empty description="暂无大纲" image={Empty.PRESENTED_IMAGE_SIMPLE} />
          ) : (
            <Tree
              treeData={treeData}
              defaultExpandAll
              showLine={{ showLeafIcon: false }}
              selectedKeys={activeNodeId ? [activeNodeId] : []}
              blockNode
              style={{ fontSize: 13 }}
            />
          )}
        </div>

        {/* 中栏：编辑器 + 论点图谱 */}
        <div
          style={{
            background: "#fff",
            borderRadius: 8,
            padding: 24,
            border: "1px solid #f0f0f0",
            overflow: "auto",
            display: "flex",
            flexDirection: "column",
          }}
        >
          {activeNode ? (
            <div style={{ flex: 1 }}>
              <div style={{ marginBottom: 16 }}>
                <Text strong style={{ fontSize: 18 }}>{activeNode.title}</Text>
                {activeNode.argument_summary && (
                  <Text type="secondary" style={{ display: "block", marginTop: 8, fontSize: 13 }}>
                    {activeNode.argument_summary}
                  </Text>
                )}
              </div>
              <TextArea
                value={editorContent}
                onChange={(e) => {
                  setEditorContent(e.target.value);
                  triggerAutoSave();
                }}
                placeholder="选中大纲节点以查看和编辑内容…"
                autoSize={{ minRows: 8 }}
                style={{
                  fontSize: 14,
                  lineHeight: 1.8,
                  fontFamily: '"Times New Roman", serif',
                }}
              />
              <div
                style={{
                  marginTop: 8,
                  display: "flex",
                  justifyContent: "flex-end",
                  alignItems: "center",
                  gap: 8,
                }}
              >
                <Text
                  type={
                    saveStatus === "saved"
                      ? "success"
                      : saveStatus === "error"
                      ? "danger"
                      : "secondary"
                  }
                  style={{ fontSize: 12 }}
                >
                  {saveStatus === "saved"
                    ? "已保存"
                    : saveStatus === "saving"
                    ? "保存中…"
                    : saveStatus === "error"
                    ? "保存失败"
                    : ""}
                </Text>
                <Tooltip title="手动保存 (1.5s 无操作自动保存)">
                  <Button
                    size="small"
                    type="text"
                    icon={<SaveOutlined />}
                    onClick={handleSave}
                    loading={saveStatus === "saving"}
                  />
                </Tooltip>
              </div>
              <div
                style={{
                  marginTop: 12,
                  display: "flex",
                  justifyContent: "space-between",
                  fontSize: 12,
                  color: "#999",
                }}
              >
                <span>字数: {editorContent.length}</span>
                <span>引用数: {(activeNode as any).citation_count || 0}</span>
                {reviewScores[activeNode.title] != null && (
                  <span>审阅评分: {reviewScores[activeNode.title]} 分</span>
                )}
              </div>

              {/* 全局论点图谱 DAG — 统筹显示整个作品的大纲结构 */}
              <Divider />
              <div style={{ marginBottom: 10 }}>
                <Text strong style={{ fontSize: 13 }}>
                  <ApartmentOutlined style={{ marginRight: 6 }} />
                  论点图谱（全局 DAG 视图）
                </Text>
              </div>
              <ArgumentGraph
                nodes={nodes}
                activeNodeId={activeNodeId}
                onNodeClick={(nodeId) => setActiveNodeId(nodeId)}
              />
            </div>
          ) : (
            <div
              style={{
                display: "flex",
                flexDirection: "column",
                alignItems: "center",
                justifyContent: "center",
                height: "100%",
                color: "#999",
              }}
            >
              <EditOutlined style={{ fontSize: 40, marginBottom: 16 }} />
              <Text type="secondary">从左侧大纲树中选择一个节点开始编辑</Text>
            </div>
          )}
        </div>

        {/* 右栏：日志 & 状态 */}
        <div
          style={{
            background: "#fff",
            borderRadius: 8,
            border: "1px solid #f0f0f0",
            display: "flex",
            flexDirection: "column",
            overflow: "hidden",
          }}
        >
          {/* 运行日志 */}
          <div
            style={{
              padding: "12px 16px",
              fontWeight: 600,
              borderBottom: "1px solid #f0f0f0",
              display: "flex",
              alignItems: "center",
              gap: 6,
            }}
          >
            <ThunderboltOutlined /> 运行日志
          </div>
          <div
            style={{
              flex: 1,
              overflow: "auto",
              padding: 12,
              fontSize: 12,
              fontFamily: '"Cascadia Code", "Fira Code", monospace',
            }}
          >
            {logs.length === 0 ? (
              <Text type="secondary" style={{ fontSize: 12 }}>暂无日志</Text>
            ) : (
              logs.map((log) => (
                <div
                  key={log.id}
                  style={{
                    padding: "4px 0",
                    color: log.level === "error" ? "#ff4d4f" : log.level === "warn" ? "#fa8c16" : "#666",
                    borderBottom: "1px solid #fafafa",
                    lineHeight: 1.6,
                  }}
                >
                  {log.message}
                </div>
              ))
            )}
          </div>

          {/* 状态面板 */}
          <div style={{ padding: "12px 16px", borderTop: "1px solid #f0f0f0" }}>
            <div style={{ fontWeight: 600, marginBottom: 8, display: "flex", alignItems: "center", gap: 6 }}>
              <SafetyCertificateOutlined /> 状态总览
            </div>
            <div style={{ display: "flex", flexDirection: "column", gap: 8 }}>

              {/* 全文进度 */}
              <div style={{ display: "flex", justifyContent: "space-between", fontSize: 12 }}>
                <Text type="secondary">全文进度</Text>
                <Text>{completedCount} / {totalCount} 节</Text>
              </div>
              <Progress percent={progressPercent} size="small" />

              {/* Token 消耗 */}
              <div style={{ display: "flex", justifyContent: "space-between", fontSize: 12 }}>
                <Text type="secondary"><DollarOutlined /> Token 消耗</Text>
                <Text>{tokenUsed.toLocaleString()}</Text>
              </div>
              <div style={{ fontSize: 11, color: "#999", textAlign: "right" }}>{costEstimate}</div>

              {/* 熔断器状态 */}
              <div style={{ display: "flex", justifyContent: "space-between", fontSize: 12 }}>
                <Text type="secondary">熔断器</Text>
                <Badge
                  status={circuitBreaker.isOpen ? "error" : circuitBreaker.errorCount > 0 ? "warning" : "success"}
                  text={`${circuitBreaker.errorCount}/${circuitBreaker.threshold}`}
                />
              </div>

              {/* 总字数 */}
              <div style={{ display: "flex", justifyContent: "space-between", fontSize: 12 }}>
                <Text type="secondary">总字数</Text>
                <Text>{currentProject.current_word_count || 0} 字</Text>
              </div>

              {/* 审阅统计 */}
              {Object.keys(reviewScores).length > 0 && (
                <div style={{ display: "flex", justifyContent: "space-between", fontSize: 12 }}>
                  <Text type="secondary">审阅章节</Text>
                  <Text>{Object.keys(reviewScores).length} 节</Text>
                </div>
              )}
            </div>
          </div>

          {/* 知识广场入口 */}
          <div style={{ padding: "12px 16px", borderTop: "1px solid #f0f0f0" }}>
            <Button
              icon={<ReadOutlined />}
              block
              onClick={() => setKnowledgePlazaOpen(true)}
            >
              知识广场
            </Button>
          </div>
        </div>
      </div>

      {/* 重命名弹窗 */}
      <Modal
        title="重命名节点"
        open={renameModalOpen}
        onOk={handleRename}
        onCancel={() => setRenameModalOpen(false)}
        okText="确定"
        cancelText="取消"
      >
        <Input value={renameValue} onChange={(e) => setRenameValue(e.target.value)} placeholder="输入新标题" />
      </Modal>

      {/* 删除节点确认弹窗（受控 Modal 替代 Modal.confirm，兼容 React 19） */}
      <Modal
        title="确认删除"
        open={deleteModalOpen}
        onOk={handleDelete}
        onCancel={() => {
          setDeleteModalOpen(false);
          setDeleteTarget(null);
        }}
        okText="删除"
        okButtonProps={{ danger: true }}
        cancelText="取消"
      >
        <p>确定要删除"{deleteTarget?.nodeTitle}"及其子节点吗？</p>
      </Modal>

      {/* 添加子节点弹窗 */}
      <Modal
        title="添加子节点"
        open={addChildModalOpen}
        onOk={handleAddChild}
        onCancel={() => setAddChildModalOpen(false)}
        okText="添加"
        cancelText="取消"
      >
        <Input value={addChildValue} onChange={(e) => setAddChildValue(e.target.value)} placeholder="输入节点标题" />
      </Modal>

      {/* 知识广场弹窗 */}
      <KnowledgePlaza
        open={knowledgePlazaOpen}
        onClose={() => setKnowledgePlazaOpen(false)}
        projectId={projectId}
      />
    </div>
  );
};

export default WritingWorkbench;