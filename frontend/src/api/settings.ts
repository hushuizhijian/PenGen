import api from "./index";
import type { AppSettings } from "../types";

export async function getSettings(): Promise<AppSettings> {
  const res = await api.get("/settings");
  return res.data.data;
}

export async function saveSettings(settings: AppSettings): Promise<void> {
  await api.put("/settings", settings);
}