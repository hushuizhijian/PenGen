import { create } from "zustand";
import type { OutlineNode } from "../types";
import * as projectApi from "../api/project";

interface OutlineState {
  nodes: OutlineNode[];
  activeNodeId: string | null;
  expandedKeys: string[];
  loading: boolean;
  error: string | null;

  fetchOutline: (projectId: string) => Promise<void>;
  updateOutline: (projectId: string, nodes: OutlineNode[]) => Promise<void>;
  generateOutline: (projectId: string) => Promise<void>;
  setActiveNode: (nodeId: string | null) => void;
  setExpandedKeys: (keys: string[]) => void;
  setNodes: (nodes: OutlineNode[]) => void;
  clearError: () => void;
}

export const useOutlineStore = create<OutlineState>((set) => ({
  nodes: [],
  activeNodeId: null,
  expandedKeys: [],
  loading: false,
  error: null,

  fetchOutline: async (projectId) => {
    set({ loading: true, error: null });
    try {
      const nodes = await projectApi.getOutline(projectId);
      set({ nodes, loading: false, expandedKeys: nodes.map((n) => n.id) });
    } catch (e: any) {
      set({ error: e.message || "获取大纲失败", loading: false });
    }
  },

  updateOutline: async (projectId, nodes) => {
    try {
      const updated = await projectApi.updateOutline(projectId, nodes);
      set({ nodes: updated });
    } catch (e: any) {
      set({ error: e.message || "更新大纲失败" });
    }
  },

  generateOutline: async (projectId) => {
    set({ loading: true, error: null });
    try {
      const nodes = await projectApi.generateOutline(projectId);
      set({ nodes, loading: false });
    } catch (e: any) {
      set({ error: e.message || "生成大纲失败", loading: false });
      throw e;
    }
  },

  setActiveNode: (nodeId) => set({ activeNodeId: nodeId }),
  setExpandedKeys: (keys) => set({ expandedKeys: keys }),
  setNodes: (nodes) => set({ nodes }),
  clearError: () => set({ error: null }),
}));