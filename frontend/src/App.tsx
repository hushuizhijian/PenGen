import React, { Suspense, lazy, useEffect } from "react";
import { Routes, Route, Navigate } from "react-router-dom";
import { ConfigProvider, App as AntApp, theme as antTheme } from "antd";
import zhCN from "antd/locale/zh_CN";
import AppLayout from "./components/layout/AppLayout";
import { useAppStore } from "./stores/useAppStore";
import { I18nProvider } from "./hooks/useI18n";
import { useKeyboardShortcuts } from "./hooks/useKeyboardShortcuts";
import { initGlobalMessageApi } from "./api/index";
import "./App.css";

// 路由级懒加载
const Dashboard = lazy(() => import("./pages/Dashboard"));
const WritingWorkbench = lazy(() => import("./pages/WritingWorkbench"));
const KnowledgeBase = lazy(() => import("./pages/KnowledgeBase"));
const CitationManager = lazy(() => import("./pages/CitationManager"));
const QualityDashboard = lazy(() => import("./pages/QualityDashboard"));

// 加载占位
const PageLoading = () => (
  <div
    style={{
      display: "flex",
      justifyContent: "center",
      alignItems: "center",
      minHeight: 300,
    }}
  >
    <span style={{ color: "#999" }}>加载中…</span>
  </div>
);

function AppRoutes() {
  // 注册全局键盘快捷键
  useKeyboardShortcuts();

  return (
    <Suspense fallback={<PageLoading />}>
      <Routes>
        <Route path="/" element={<Dashboard />} />
        <Route path="/projects/:projectId" element={<WritingWorkbench />} />
        <Route path="/projects/:projectId/citations" element={<CitationManager />} />
        <Route path="/projects/:projectId/quality" element={<QualityDashboard />} />
        <Route path="/knowledge" element={<KnowledgeBase />} />
        <Route path="*" element={<Navigate to="/" replace />} />
      </Routes>
    </Suspense>
  );
}

function AppMessageInitializer({ children }: { children: React.ReactNode }) {
  const { message } = AntApp.useApp();
  useEffect(() => {
    initGlobalMessageApi(message);
  }, [message]);
  return <>{children}</>;
}

function App() {
  const theme = useAppStore((s) => s.theme);

  return (
    <I18nProvider locale="zh-CN">
      <ConfigProvider
        locale={zhCN}
        theme={{
          algorithm:
            theme === "dark" ? antTheme.darkAlgorithm : antTheme.defaultAlgorithm,
          token: {
            colorPrimary: "#1677ff",
            borderRadius: 6,
          },
        }}
      >
        <AntApp>
          <AppMessageInitializer>
            <AppLayout>
              <AppRoutes />
            </AppLayout>
          </AppMessageInitializer>
        </AntApp>
      </ConfigProvider>
    </I18nProvider>
  );
}

export default App;