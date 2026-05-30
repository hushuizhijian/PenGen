import api from "./index";

export interface CitationItem {
  id: string;
  document_id: string;
  chunk_id: string;
  formatted_text: string;
  authors: string;
  year: number;
  title: string;
  journal?: string;
  doi?: string;
  url?: string;
  usage_count: number;
  source_file: string;
}

export async function getCitations(projectId: string): Promise<CitationItem[]> {
  const res = await api.get(`/projects/${projectId}/citations`);
  return res.data.data;
}

export async function updateCitationStyle(projectId: string, style: string): Promise<void> {
  await api.put(`/projects/${projectId}/citations/style`, { style });
}