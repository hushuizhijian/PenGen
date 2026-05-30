import React, { createContext, useContext, useCallback, useMemo } from "react";

// 支持插值：t("welcome", { name: "张三" }) => "欢迎, 张三"
type Interpolations = Record<string, string | number>;

interface I18nContextValue {
  t: (key: string, params?: Interpolations) => string;
  locale: string;
}

const I18nContext = createContext<I18nContextValue>({
  t: (k) => k,
  locale: "zh-CN",
});

// 简体中文词条
const zhCN: Record<string, string> = {
  "app.title": "PenGen",
  "app.subtitle": "AI 学术写作助手",
  "nav.dashboard": "仪表盘",
  "nav.workbench": "写作工作台",
  "nav.knowledge": "知识库",
  "nav.citations": "引用管理",
  "nav.quality": "质量监控",
  "sidebar.overview": "数据概览",
  "sidebar.total_projects": "项目总数",
  "sidebar.active_projects": "活跃项目",
  "sidebar.completed": "已完成",
  "sidebar.total_words": "总字数",
  "sidebar.phase_dist": "阶段分布",
  "sidebar.quick_actions": "快捷操作",
  "sidebar.new_project": "新建项目",
  "sidebar.knowledge_base": "知识库",
  "sidebar.llm_console": "LLM 控制台",
  "sidebar.quality_monitor": "质量监控",
  "dashboard.my_projects": "我的项目",
  "dashboard.project_count": "共 {count} 个项目",
  "dashboard.search_placeholder": "搜索项目…",
  "dashboard.new_project_btn": "新建项目",
  "dashboard.empty_no_project": "还没有项目，点击上方按钮创建第一个",
  "dashboard.empty_no_match": "没有匹配的项目",
  "dashboard.delete_confirm": "确定删除该项目？",
  "dashboard.create_title": "新建论文项目",
  "dashboard.form_title": "项目标题",
  "dashboard.form_discipline": "学科分类",
  "dashboard.form_citation": "引用格式",
  "dashboard.form_target_words": "目标字数",
  "settings.title": "应用设置",
  "settings.subtitle": "配置写作环境与模型引擎",
  "settings.save": "保存设置",
  "settings.cancel": "取消",
  "settings.tab_appearance": "外观 & 显示",
  "settings.tab_writing": "写作偏好",
  "settings.tab_autopilot": "全托管控制",
  "settings.tab_llm": "模型引擎",
  "knowledge.title": "知识库",
  "knowledge.indexed": "{indexed} / {total} 文档已索引",
  "knowledge.upload": "上传文档",
  "knowledge.upload_hint": "点击或拖拽文件到此处上传",
  "knowledge.upload_formats": "支持 PDF、Word (DOCX)、HTML、纯文本 (TXT)、Markdown",
  "knowledge.index_progress": "索引进度",
  "knowledge.search_test": "检索测试",
  "knowledge.search_placeholder": "输入检索关键词或问题…",
  "knowledge.search_btn": "检索",
  "knowledge.no_results": "暂无结果",
  "knowledge.batch_delete": "批量删除 ({count})",
  "knowledge.batch_delete_confirm": "确定删除选中的 {count} 个文档？",
  "citations.title": "引用管理",
  "citations.count": "{count} 条引用",
  "citations.format": "引用格式",
  "citations.back": "返回工作台",
  "citations.refresh": "刷新",
  "citations.detail": "引用详情",
  "citations.copy": "复制引用文本",
  "citations.empty": "该项目暂无引用记录",
  "quality.title": "质量监控",
  "quality.back": "返回工作台",
  "quality.refresh": "刷新",
  "quality.sections_table": "各节质量明细",
  "quality.no_sections": "暂无章节质量数据",
  "help.shortcuts_title": "键盘快捷键",
  "help.shortcut_search": "全局搜索",
  "help.shortcut_home": "返回首页",
  "help.shortcut_settings": "打开设置",
  "help.shortcut_llm": "LLM 控制台",
  "help.shortcut_help": "打开帮助",
  "help.shortcut_esc": "关闭弹窗",
  "common.loading": "加载中…",
  "common.empty": "暂无数据",
  "common.error": "出错了",
  "common.retry": "重试",
  "common.confirm": "确定",
  "common.cancel": "取消",
  "common.save": "保存",
  "common.delete": "删除",
  "common.copy": "复制",
  "common.export": "导出",
};

function interpolate(text: string, params?: Interpolations): string {
  if (!params) return text;
  return text.replace(/\{(\w+)\}/g, (_, key) => {
    return String(params[key] ?? `{${key}}`);
  });
}

export const I18nProvider: React.FC<{
  locale?: string;
  children: React.ReactNode;
}> = ({ locale = "zh-CN", children }) => {
  const t = useCallback(
    (key: string, params?: Interpolations) => {
      const entry = zhCN[key];
      if (!entry) return key;
      return interpolate(entry, params);
    },
    []
  );

  const value = useMemo(() => ({ t, locale }), [t, locale]);

  return <I18nContext.Provider value={value}>{children}</I18nContext.Provider>;
};

export function useI18n() {
  return useContext(I18nContext);
}

export default useI18n;