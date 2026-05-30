import { create } from "zustand";
import type { AppSettings } from "../types";
import { DEFAULT_SETTINGS } from "../types";

interface SettingsState {
  settings: AppSettings;
  settingsOpen: boolean;

  setSettings: (settings: AppSettings) => void;
  setSettingsOpen: (open: boolean) => void;
  updateAppearance: (partial: Partial<AppSettings["appearance"]>) => void;
  updateWritingPrefs: (partial: Partial<AppSettings["writing_prefs"]>) => void;
  updateAutopilot: (partial: Partial<AppSettings["autopilot"]>) => void;
}

export const useSettingsStore = create<SettingsState>((set) => ({
  settings: DEFAULT_SETTINGS,
  settingsOpen: false,

  setSettings: (settings) => set({ settings }),
  setSettingsOpen: (open) => set({ settingsOpen: open }),
  updateAppearance: (partial) =>
    set((s) => ({
      settings: { ...s.settings, appearance: { ...s.settings.appearance, ...partial } },
    })),
  updateWritingPrefs: (partial) =>
    set((s) => ({
      settings: { ...s.settings, writing_prefs: { ...s.settings.writing_prefs, ...partial } },
    })),
  updateAutopilot: (partial) =>
    set((s) => ({
      settings: { ...s.settings, autopilot: { ...s.settings.autopilot, ...partial } },
    })),
}));