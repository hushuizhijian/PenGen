import { create } from "zustand";
import type { QualityReport } from "../types";
import * as qualityApi from "../api/quality";

interface QualityState {
  report: QualityReport | null;
  loading: boolean;
  error: string | null;

  fetchReport: (projectId: string) => Promise<void>;
  clearReport: () => void;
}

export const useQualityStore = create<QualityState>((set) => ({
  report: null,
  loading: false,
  error: null,

  fetchReport: async (projectId) => {
    set({ loading: true, error: null });
    try {
      const report = await qualityApi.getQualityReport(projectId);
      set({ report, loading: false });
    } catch (e: any) {
      set({ error: e.message || "获取质量报告失败", loading: false });
    }
  },

  clearReport: () => set({ report: null }),
}));