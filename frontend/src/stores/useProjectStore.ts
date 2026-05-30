import { create } from "zustand";
import type { ProjectItem } from "../types";
import * as projectApi from "../api/project";

interface ProjectState {
  projects: ProjectItem[];
  currentProject: ProjectItem | null;
  loading: boolean;
  error: string | null;

  fetchProjects: () => Promise<void>;
  fetchProject: (id: string) => Promise<void>;
  createProject: (data: Parameters<typeof projectApi.createProject>[0]) => Promise<ProjectItem>;
  updateProject: (id: string, data: Parameters<typeof projectApi.updateProject>[1]) => Promise<void>;
  deleteProject: (id: string) => Promise<void>;
  setCurrentProject: (project: ProjectItem | null) => void;
  clearError: () => void;
}

export const useProjectStore = create<ProjectState>((set, get) => ({
  projects: [],
  currentProject: null,
  loading: false,
  error: null,

  fetchProjects: async () => {
    set({ loading: true, error: null });
    try {
      const projects = await projectApi.listProjects();
      set({ projects, loading: false });
    } catch (e: any) {
      set({ error: e.message || "获取项目列表失败", loading: false });
    }
  },

  fetchProject: async (id) => {
    set({ loading: true, error: null });
    try {
      const project = await projectApi.getProject(id);
      set({ currentProject: project, loading: false });
    } catch (e: any) {
      set({ error: e.message || "获取项目详情失败", loading: false });
    }
  },

  createProject: async (data) => {
    const project = await projectApi.createProject(data);
    set((s) => ({ projects: [project, ...s.projects] }));
    return project;
  },

  updateProject: async (id, data) => {
    const updated = await projectApi.updateProject(id, data);
    set((s) => ({
      projects: s.projects.map((p) => (p.id === id ? updated : p)),
      currentProject: s.currentProject?.id === id ? updated : s.currentProject,
    }));
  },

  deleteProject: async (id) => {
    await projectApi.deleteProject(id);
    set((s) => ({
      projects: s.projects.filter((p) => p.id !== id),
      currentProject: s.currentProject?.id === id ? null : s.currentProject,
    }));
  },

  setCurrentProject: (project) => set({ currentProject: project }),
  clearError: () => set({ error: null }),
}));