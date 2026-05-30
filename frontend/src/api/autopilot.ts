import api, { buildBackendUrl } from "./index";
import type { AutopilotSession } from "../types";

export async function startAutopilot(projectId: string): Promise<AutopilotSession> {
  const res = await api.post(`/projects/${projectId}/autopilot/start`);
  return res.data.data;
}

export async function pauseAutopilot(projectId: string): Promise<void> {
  await api.post(`/projects/${projectId}/autopilot/pause`);
}

export async function resumeAutopilot(projectId: string): Promise<void> {
  await api.post(`/projects/${projectId}/autopilot/resume`);
}

export function getAutopilotStreamUrl(projectId: string): string {
  return buildBackendUrl(`/api/projects/${projectId}/autopilot/stream`);
}
