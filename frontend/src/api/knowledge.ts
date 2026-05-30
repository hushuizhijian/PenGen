import api from "./index";
import type {
  DocumentItem,
  SearchResult,
  SearchInput,
  FolderItem,
  CreateFolderInput,
  RenameFolderInput,
  MoveDocumentInput,
} from "../types";

export async function uploadDocument(file: File, folderId?: string): Promise<DocumentItem> {
  const formData = new FormData();
  formData.append("file", file);
  const params = folderId ? `?folder_id=${folderId}` : "";
  const res = await api.post(`/knowledge/upload${params}`, formData, {
    headers: { "Content-Type": "multipart/form-data" },
  });
  return res.data.data;
}

export async function listDocuments(folderId?: string): Promise<DocumentItem[]> {
  const params = folderId ? `?folder_id=${folderId}` : "";
  const res = await api.get(`/knowledge/documents${params}`);
  return res.data.data;
}

export async function deleteDocument(id: string): Promise<void> {
  await api.delete(`/knowledge/documents/${id}`);
}

export async function addDocument(data: {
  file_name: string;
  file_path: string;
  file_type: string;
  content: string;
  folder_id?: string;
}): Promise<DocumentItem> {
  const res = await api.post("/knowledge/documents", data);
  return res.data.data;
}

export async function searchKnowledge(data: SearchInput): Promise<SearchResult[]> {
  const res = await api.post("/knowledge/search", data);
  return res.data.data;
}

// ── 文件夹 API ──

export async function listFolders(): Promise<FolderItem[]> {
  const res = await api.get("/knowledge/folders");
  return res.data.data;
}

export async function createFolder(data: CreateFolderInput): Promise<FolderItem> {
  const res = await api.post("/knowledge/folders", data);
  return res.data.data;
}

export async function renameFolder(id: string, data: RenameFolderInput): Promise<void> {
  await api.put(`/knowledge/folders/${id}`, data);
}

export async function deleteFolder(id: string): Promise<void> {
  await api.delete(`/knowledge/folders/${id}`);
}

export async function moveDocumentToFolder(id: string, data: MoveDocumentInput): Promise<void> {
  await api.put(`/knowledge/documents/${id}/move`, data);
}

// ── 文风模板 & 写作提示词 API ──

import type { StyleTemplateItem, PromptTemplateItem } from "../types";

export async function listStyles(): Promise<StyleTemplateItem[]> {
  const res = await api.get("/styles");
  return res.data.data;
}

export async function listPrompts(): Promise<PromptTemplateItem[]> {
  const res = await api.get("/prompts");
  return res.data.data;
}