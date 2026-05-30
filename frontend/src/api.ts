import axios from "axios";

const api = axios.create({
  baseURL: "/api",
  timeout: 30000,
});

// ── 项目管理 ──

export interface ProjectItem {
  id: string;
  title: string;
  citation_style: string;
  target_word_count: number;
  current_word_count: number;
  status: string;
}

export async function listProjects(): Promise<ProjectItem[]> {
  const res = await api.get("/projects");
  return res.data.data;
}

export async function createProject(data: {
  title: string;
  citation_style: string;
  target_word_count: number;
  discipline?: string;
}): Promise<ProjectItem> {
  const res = await api.post("/projects", data);
  return res.data.data;
}

export async function deleteProject(id: string): Promise<void> {
  await api.delete(`/projects/${id}`);
}

// ── 大纲 ──

export interface OutlineNode {
  id: string;
  title: string;
  level: number;
  parent_id: string | null;
  status: string;
  content: string | null;
}

export async function getOutline(projectId: string): Promise<OutlineNode[]> {
  const res = await api.get(`/projects/${projectId}/outline`);
  return res.data.data;
}

// ── 知识库 ──

export interface DocumentItem {
  id: string;
  file_name: string;
  file_type: string;
  chunk_count: number;
  indexed: boolean;
}

export async function listDocuments(): Promise<DocumentItem[]> {
  const res = await api.get("/knowledge/documents");
  return res.data.data;
}

export async function addDocument(data: {
  file_name: string;
  file_path: string;
  file_type: string;
  content: string;
}): Promise<DocumentItem> {
  const res = await api.post("/knowledge/documents", data);
  return res.data.data;
}

export async function deleteDocument(id: string): Promise<void> {
  await api.delete(`/knowledge/documents/${id}`);
}

// ── 自动驾驶 ──

export async function startAutopilot(projectId: string) {
  const res = await api.post("/writing/autopilot/start", { project_id: projectId });
  return res.data.data;
}