import api from "./index";

export interface SectionData {
  id: string;
  title: string;
  content: string;
  citations: string[];
}

export async function getSection(projectId: string, sectionId: string): Promise<SectionData> {
  const res = await api.get(`/projects/${projectId}/sections/${sectionId}`);
  return res.data.data;
}

export async function writeSection(projectId: string, sectionId: string): Promise<void> {
  await api.post(`/projects/${projectId}/sections/${sectionId}/write`);
}

export async function saveSection(projectId: string, sectionId: string, content: string): Promise<void> {
  await api.put(`/projects/${projectId}/sections/${sectionId}`, { content });
}