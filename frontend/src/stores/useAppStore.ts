import { create } from "zustand";
import type { ThemeMode } from "../types";

interface AppState {
  sidebarCollapsed: boolean;
  theme: ThemeMode;
  aboutOpen: boolean;
  helpOpen: boolean;
  llmConsoleOpen: boolean;
  knowledgePlazaOpen: boolean;

  toggleSidebar: () => void;
  setSidebarCollapsed: (collapsed: boolean) => void;
  setTheme: (theme: ThemeMode) => void;
  setAboutOpen: (open: boolean) => void;
  setHelpOpen: (open: boolean) => void;
  setLlmConsoleOpen: (open: boolean) => void;
  setKnowledgePlazaOpen: (open: boolean) => void;
}

export const useAppStore = create<AppState>((set) => ({
  sidebarCollapsed: false,
  theme: "light",
  aboutOpen: false,
  helpOpen: false,
  llmConsoleOpen: false,
  knowledgePlazaOpen: false,

  toggleSidebar: () => set((s) => ({ sidebarCollapsed: !s.sidebarCollapsed })),
  setSidebarCollapsed: (collapsed) => set({ sidebarCollapsed: collapsed }),
  setTheme: (theme) => set({ theme }),
  setAboutOpen: (open) => set({ aboutOpen: open }),
  setHelpOpen: (open) => set({ helpOpen: open }),
  setLlmConsoleOpen: (open) => set({ llmConsoleOpen: open }),
  setKnowledgePlazaOpen: (open) => set({ knowledgePlazaOpen: open }),
}));