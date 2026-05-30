import React from "react";
import { Layout, Button, Space, Tooltip } from "antd";
import {
  BulbOutlined,
  QuestionCircleOutlined,
  InfoCircleOutlined,
  SettingOutlined,
  MenuFoldOutlined,
  MenuUnfoldOutlined,
} from "@ant-design/icons";
import type { ThemeMode } from "../../types";
import { useSettingsStore } from "../../stores/useSettingsStore";
import { useAppStore } from "../../stores/useAppStore";
import StatsSidebar from "../sidebar/StatsSidebar";
import AppSettingsModal from "../settings/AppSettingsModal";
import LLMControlPanel from "../llm/LLMControlPanel";
import { KnowledgePlaza } from "../KnowledgePlaza";

const { Header, Sider, Content } = Layout;

const AppLayout: React.FC<{ children: React.ReactNode }> = ({ children }) => {
  const sidebarCollapsed = useAppStore((s) => s.sidebarCollapsed);
  const toggleSidebar = useAppStore((s) => s.toggleSidebar);
  const setTheme = useAppStore((s) => s.setTheme);
  const theme = useAppStore((s) => s.theme);
  const setAboutOpen = useAppStore((s) => s.setAboutOpen);
  const setHelpOpen = useAppStore((s) => s.setHelpOpen);
  const setSettingsOpen = useSettingsStore((s) => s.setSettingsOpen);
  const llmConsoleOpen = useAppStore((s) => s.llmConsoleOpen);
  const setLlmConsoleOpen = useAppStore((s) => s.setLlmConsoleOpen);
  const knowledgePlazaOpen = useAppStore((s) => s.knowledgePlazaOpen);
  const setKnowledgePlazaOpen = useAppStore((s) => s.setKnowledgePlazaOpen);

  const toggleTheme = () => {
    const next: ThemeMode = theme === "light" ? "dark" : "light";
    setTheme(next);
  };

  return (
    <Layout style={{ minHeight: "100vh" }}>
      {/* 顶部导航 */}
      <Header
        style={{
          background: theme === "dark" ? "#141414" : "#001529",
          display: "flex",
          alignItems: "center",
          justifyContent: "space-between",
          padding: "0 20px",
          height: 56,
          lineHeight: "56px",
        }}
      >
        <div style={{ display: "flex", alignItems: "center", gap: 16 }}>
          <span
            style={{
              color: "#fff",
              fontSize: 18,
              fontWeight: 700,
              letterSpacing: 1,
            }}
          >
            PenGen
          </span>
          <span style={{ color: "rgba(255,255,255,0.45)", fontSize: 13 }}>
            AI 学术写作助手
          </span>
        </div>

        {/* 右上角工具栏 */}
        <Space size={4}>
          <Tooltip title="切换主题">
            <Button
              type="text"
              icon={<BulbOutlined />}
              onClick={toggleTheme}
              style={{ color: "rgba(255,255,255,0.65)" }}
            />
          </Tooltip>
          <Tooltip title="设置">
            <Button
              type="text"
              icon={<SettingOutlined />}
              onClick={() => setSettingsOpen(true)}
              style={{ color: "rgba(255,255,255,0.65)" }}
            />
          </Tooltip>
          <Tooltip title="帮助">
            <Button
              type="text"
              icon={<QuestionCircleOutlined />}
              onClick={() => setHelpOpen(true)}
              style={{ color: "rgba(255,255,255,0.65)" }}
            />
          </Tooltip>
          <Tooltip title="关于">
            <Button
              type="text"
              icon={<InfoCircleOutlined />}
              onClick={() => setAboutOpen(true)}
              style={{ color: "rgba(255,255,255,0.65)" }}
            />
          </Tooltip>
        </Space>
      </Header>

      <Layout>
        {/* 左侧边栏 */}
        <Sider
          width={260}
          collapsible
          collapsed={sidebarCollapsed}
          onCollapse={toggleSidebar}
          trigger={null}
          theme="light"
          style={{
            borderRight: "1px solid #f0f0f0",
            background: "#fafafa",
          }}
        >
          <div
            style={{
              display: "flex",
              alignItems: "center",
              justifyContent: "flex-end",
              padding: "8px 12px",
              borderBottom: "1px solid #f0f0f0",
            }}
          >
            <Button
              type="text"
              size="small"
              icon={sidebarCollapsed ? <MenuUnfoldOutlined /> : <MenuFoldOutlined />}
              onClick={toggleSidebar}
            />
          </div>
          {!sidebarCollapsed && <StatsSidebar />}
        </Sider>

        {/* 内容区 */}
        <Content
          style={{
            padding: 24,
            background: theme === "dark" ? "#141414" : "#f0f2f5",
            minHeight: "calc(100vh - 56px)",
            overflow: "auto",
          }}
        >
          {children}
        </Content>
      </Layout>

      <AppSettingsModal />
      <LLMControlPanel open={llmConsoleOpen} onClose={() => setLlmConsoleOpen(false)} />
      <KnowledgePlaza
        open={knowledgePlazaOpen}
        onClose={() => setKnowledgePlazaOpen(false)}
      />
    </Layout>
  );
};

export default AppLayout;