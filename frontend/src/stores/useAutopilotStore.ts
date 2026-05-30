import { create } from "zustand";
import type { AutopilotSession, LogEntry, AutopilotPhase } from "../types";

interface AutopilotState {
  session: AutopilotSession | null;
  logs: LogEntry[];
  isRunning: boolean;
  currentPhase: AutopilotPhase | null;

  setSession: (session: AutopilotSession | null) => void;
  setRunning: (running: boolean) => void;
  setPhase: (phase: AutopilotPhase) => void;
  addLog: (log: LogEntry) => void;
  clearLogs: () => void;
  reset: () => void;
}

export const useAutopilotStore = create<AutopilotState>((set) => ({
  session: null,
  logs: [],
  isRunning: false,
  currentPhase: null,

  setSession: (session) => set({ session }),
  setRunning: (running) => set({ isRunning: running }),
  setPhase: (phase) => set({ currentPhase: phase }),
  addLog: (log) =>
    set((s) => ({
      logs: [...s.logs.slice(-199), log],
    })),
  clearLogs: () => set({ logs: [] }),
  reset: () => set({ session: null, logs: [], isRunning: false, currentPhase: null }),
}));