import api from "./index";
import type { QualityReport } from "../types";

export async function getQualityReport(projectId: string): Promise<QualityReport> {
  const res = await api.get(`/projects/${projectId}/quality/report`);
  return res.data.data;
}