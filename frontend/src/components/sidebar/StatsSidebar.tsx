import React, { useEffect } from "react";
import { useNavigate } from "react-router-dom";
import { Typography, Space, Tag, Button, Tooltip, Divider, Progress } from "antd";
import { PlusOutlined,
  FileTextOutlined,
  RocketOutlined,
  ReadOutlined,
  ThunderboltOutlined,
} from "@ant-design/icons";
import { useProjectStore } from "../../stores/useProjectStore";
import { useAppStore } from "../../stores/useAppStore";
import dayjs from "dayjs";

const { Text, Title } = Typography;

// 各阶段对应的颜色
const STATUS_COLORS: Record<string, string> = {
  draft: "default",
  writing: "processing",
  completed: "success",
  archived: "default",
};

const STATUS_LABELS: Record<string, string> = {
  draft: "草稿",
  writing: "写作中",
  completed: "已完成",
  archived: "已归档",
};

// 统计卡片
interface StatCardProps {
  label: string;
  value: number | string;
  color?: string;
}

const StatCard: React.FC<StatCardProps> = ({ label, value, color = "#1677ff" }) => (
  <div
    style={{
      background: "#fff",
      borderRadius: 8,
      padding: "12px 16px",
      marginBottom: 8,
      border: "1px solid #f0f0f0",
    }}
  >
    <Text type="secondary" style={{ fontSize: 12 }}>
      {label}
    </Text>
    <div style={{ fontSize: 22, fontWeight: 700, color, marginTop: 4 }}>
      {value}
    </div>
  </div>
);

// 阶段分布条
const PhaseBar: React.FC<{ projects: Array<{ status: string }> }> = ({ projects }) => {
  const groups: Record<string, number> = {};
  projects.forEach((p) => {
    groups[p.status] = (groups[p.status] || 0) + 1;
  });

  const phases = [
    { key: "draft", label: "草稿", color: "#d9d9d9" },
    { key: "writing", label: "写作中", color: "#1677ff" },
    { key: "completed", label: "已完成", color: "#52c41a" },
    { key: "archived", label: "已归档", color: "#8c8c8c" },
  ];

  return (
    <div style={{ marginTop: 12 }}>
      <Text type="secondary" style={{ fontSize: 12 }}>
        阶段分布
      </Text>
      <div style={{ display: "flex", gap: 4, marginTop: 6 }}>
        {phases.map((p) => {
          const count = groups[p.key] || 0;
          return (
            <Tooltip key={p.key} title={`${p.label}: ${count} 个`}>
              <div
                style={{
                  flex: count || 0.5,
                  height: 8,
                  borderRadius: 4,
                  background: count ? p.color : "#f0f0f0",
                  minWidth: 4,
                }}
              />
            </Tooltip>
          );
        })}
      </div>
      <div style={{ display: "flex", gap: 12, marginTop: 4 }}>
        {phases.map((p) => (
          <Text key={p.key} style={{ fontSize: 11, color: "#999" }}>
            <span
              style={{
                display: "inline-block",
                width: 6,
                height: 6,
                borderRadius: 3,
                background: p.color,
                marginRight: 3,
                verticalAlign: "middle",
              }}
            />
            {(groups[p.key] || 0)}
          </Text>
        ))}
      </div>
    </div>
  );
};

const StatsSidebar: React.FC = () => {
  const navigate = useNavigate();
  const projects = useProjectStore((s) => s.projects);
  const fetchProjects = useProjectStore((s) => s.fetchProjects);
  const setLlmConsoleOpen = useAppStore((s) => s.setLlmConsoleOpen);

  useEffect(() => {
    fetchProjects();
  }, [fetchProjects]);

  const totalProjects = projects.length;
  const activeProjects = projects.filter(
    (p) => p.status === "writing" || p.status === "draft"
  ).length;
  const completedProjects = projects.filter((p) => p.status === "completed").length;

  const totalWords = projects.reduce((sum, p) => sum + (p.current_word_count || 0), 0);

  return (
    <div style={{ padding: "12px 14px", overflow: "auto", height: "calc(100vh - 100px)" }}>
      {/* 数据概览 */}
      <Text type="secondary" style={{ fontSize: 11, textTransform: "uppercase", letterSpacing: 1 }}>
        数据概览
      </Text>
      <div style={{ marginTop: 8 }}>
        <StatCard label="项目总数" value={totalProjects} />
        <StatCard label="活跃项目" value={activeProjects} color="#fa8c16" />
        <StatCard label="已完成" value={completedProjects} color="#52c41a" />
        <StatCard label="总字数" value={totalWords.toLocaleString()} color="#722ed1" />
      </div>

      {/* 阶段分布 */}
      <PhaseBar projects={projects} />

      <Divider style={{ margin: "16px 0 12px" }} />

      {/* 快捷操作 */}
      <Text type="secondary" style={{ fontSize: 11, textTransform: "uppercase", letterSpacing: 1 }}>
        快捷操作
      </Text>
      <div style={{ display: "grid", gridTemplateColumns: "1fr 1fr", gap: 8, marginTop: 8 }}>
        <Button
          type="default"
          block
          icon={<PlusOutlined />}
          onClick={() => navigate("/")}
          size="small"
          style={{ height: 36, fontSize: 12 }}
        >
          新建项目
        </Button>
        <Button
          type="default"
          block
          icon={<RocketOutlined />}
          onClick={() => navigate("/knowledge")}
          size="small"
          style={{ height: 36, fontSize: 12 }}
        >
          知识库
        </Button>
        <Button
          type="default"
          block
          icon={<ThunderboltOutlined />}
          onClick={() => setLlmConsoleOpen(true)}
          size="small"
          style={{ height: 36, fontSize: 12 }}
        >
          LLM 控制台
        </Button>
        <Button
          type="default"
          block
          icon={<ReadOutlined />}
          onClick={() => useAppStore.getState().setKnowledgePlazaOpen(true)}
          size="small"
          style={{ height: 36, fontSize: 12 }}
        >
          知识广场
        </Button>
      </div>

      {/* 最近项目 */}
      <Divider style={{ margin: "16px 0 12px" }} />
      <Text type="secondary" style={{ fontSize: 11, textTransform: "uppercase", letterSpacing: 1 }}>
        最近项目
      </Text>
      <div style={{ marginTop: 8 }}>
        {projects.slice(0, 5).map((p) => (
          <Tooltip key={p.id} title={p.title}>
            <div
              onClick={() => navigate(`/projects/${p.id}`)}
              style={{
                padding: "6px 8px",
                borderRadius: 6,
                cursor: "pointer",
                marginBottom: 4,
                transition: "background 0.2s",
                display: "flex",
                alignItems: "center",
                justifyContent: "space-between",
              }}
              onMouseEnter={(e) => {
                (e.currentTarget as HTMLElement).style.background = "#e6f4ff";
              }}
              onMouseLeave={(e) => {
                (e.currentTarget as HTMLElement).style.background = "transparent";
              }}
            >
              <Text
                ellipsis
                style={{ fontSize: 13, maxWidth: 150, flex: 1 }}
              >
                {p.title}
              </Text>
              <Tag
                color={STATUS_COLORS[p.status] || "default"}
                style={{ fontSize: 10, lineHeight: "16px", marginLeft: 6 }}
              >
                {STATUS_LABELS[p.status] || p.status}
              </Tag>
            </div>
          </Tooltip>
        ))}
        {projects.length === 0 && (
          <Text type="secondary" style={{ fontSize: 12 }}>
            暂无项目
          </Text>
        )}
      </div>
    </div>
  );
};

export default React.memo(StatsSidebar);