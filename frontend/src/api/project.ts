import api from "./index";
import type { ProjectItem, CreateProjectInput, OutlineNode } from "../types";

export async function listProjects(): Promise<ProjectItem[]> {
  const res = await api.get("/projects");
  return res.data.data;
}

export async function createProject(data: CreateProjectInput): Promise<ProjectItem> {
  const res = await api.post("/projects", data);
  return res.data.data;
}

export async function getProject(id: string): Promise<ProjectItem> {
  const res = await api.get(`/projects/${id}`);
  return res.data.data;
}

export async function updateProject(id: string, data: Partial<CreateProjectInput>): Promise<ProjectItem> {
  const res = await api.put(`/projects/${id}`, data);
  return res.data.data;
}

export async function deleteProject(id: string): Promise<void> {
  await api.delete(`/projects/${id}`);
}

export async function getOutline(projectId: string): Promise<OutlineNode[]> {
  const res = await api.get(`/projects/${projectId}/outline`);
  return res.data.data;
}

export async function updateOutline(projectId: string, nodes: OutlineNode[]): Promise<OutlineNode[]> {
  const res = await api.put(`/projects/${projectId}/outline`, { nodes });
  return res.data.data;
}

export async function generateOutline(projectId: string): Promise<OutlineNode[]> {
  const res = await api.post(`/projects/${projectId}/outline/generate`);
  return res.data.data;
}

export async function addOutlineNode(
  projectId: string,
  title: string,
  parentId?: string | null,
  level?: number,
): Promise<OutlineNode> {
  const res = await api.post(`/projects/${projectId}/outline/node`, {
    title,
    parent_id: parentId,
    level,
  });
  return res.data.data;
}

export async function deleteOutlineNode(projectId: string, nodeId: string): Promise<OutlineNode[]> {
  const res = await api.delete(`/projects/${projectId}/outline/node/${nodeId}`);
  return res.data.data;
}

export async function renameOutlineNode(
  projectId: string,
  nodeId: string,
  title: string,
): Promise<OutlineNode> {
  const res = await api.put(`/projects/${projectId}/outline/node/${nodeId}/rename`, { title });
  return res.data.data;
}

export interface AutopilotStatus {
  session_id: string;
  status: string;
  current_phase: string;
  current_section?: string;
  token_used: number;
  error_count: number;
  completed_sections?: number;
  total_sections?: number;
  progress_percent?: number;
}

export async function checkAutopilotStatus(projectId: string): Promise<AutopilotStatus> {
  const res = await api.get(`/projects/${projectId}/autopilot/status`);
  return res.data.data;
}

export async function startAutopilot(projectId: string): Promise<AutopilotStatus> {
  const res = await api.post(`/projects/${projectId}/autopilot/start`);
  return res.data.data;
}

export async function pauseAutopilot(projectId: string): Promise<AutopilotStatus> {
  const res = await api.post(`/projects/${projectId}/autopilot/pause`);
  return res.data.data;
}

export async function resumeAutopilot(projectId: string): Promise<AutopilotStatus> {
  const res = await api.post(`/projects/${projectId}/autopilot/resume`);
  return res.data.data;
}

export interface CircuitBreakerStatus {
  error_count: number;
  threshold: number;
  is_open: boolean;
  is_running: boolean;
}

export async function getCircuitBreaker(projectId: string): Promise<CircuitBreakerStatus> {
  const res = await api.get(`/projects/${projectId}/autopilot/circuit-breaker`);
  return res.data.data;
}

// ── 知识广场链接 API ──

export async function listProjectLinks(projectId: string): Promise<import("../types").ProjectLinkItem[]> {
  const res = await api.get(`/projects/${projectId}/knowledge-links`);
  return res.data.data;
}

export async function createProjectLink(
  projectId: string,
  data: { resource_id: string; resource_name?: string; link_type: string },
): Promise<import("../types").ProjectLinkItem> {
  const res = await api.post(`/projects/${projectId}/knowledge-links`, data);
  return res.data.data;
}

export async function deleteProjectLink(projectId: string, linkId: string): Promise<void> {
  await api.delete(`/projects/${projectId}/knowledge-links/${linkId}`);
}

// ── 导出 API ──

/// 导出整个作品为 Markdown 文件，触发浏览器下载
/// 使用 axios blob 方式获取文件内容，通过 Blob URL 触发下载，兼容性最好
export async function exportProject(projectId: string): Promise<void> {
  const response = await api.get(`/projects/${projectId}/export`, {
    responseType: "blob",
  });

  // 从 Content-Disposition 头提取服务端指定的文件名
  const disposition = response.headers["content-disposition"] as string | undefined;
  let filename = "export.md";
  if (disposition) {
    const match = disposition.match(/filename\*?=(?:UTF-8'')?"?([^";\s]+)"?/);
    if (match) {
      filename = decodeURIComponent(match[1]);
    }
  }

  const blob = new Blob([response.data], { type: "text/markdown;charset=utf-8" });
  const url = window.URL.createObjectURL(blob);

  const link = document.createElement("a");
  link.href = url;
  link.download = filename;
  document.body.appendChild(link);
  link.click();
  document.body.removeChild(link);

  // 释放 Blob URL 内存
  window.URL.revokeObjectURL(url);
}