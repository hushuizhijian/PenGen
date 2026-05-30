export type ThemeMode = 'light' | 'dark' | 'system';

export interface AppearanceConfig {
  theme: ThemeMode;
  font_scale: number;
  sidebar_collapsed: boolean;
}

export interface WritingPrefs {
  default_target_words: number;
  default_citation_style: string;
  citation_density: 'low' | 'medium' | 'high';
  auto_save_interval: number;
}

export interface AutopilotConfig {
  max_retry_count: number;
  review_threshold: number;
  circuit_breaker_limit: number;
  enable_auto_review: boolean;
}

export interface AppSettings {
  appearance: AppearanceConfig;
  writing_prefs: WritingPrefs;
  autopilot: AutopilotConfig;
}

export const DEFAULT_APPEARANCE: AppearanceConfig = {
  theme: 'light',
  font_scale: 1,
  sidebar_collapsed: false,
};

export const DEFAULT_WRITING_PREFS: WritingPrefs = {
  default_target_words: 8000,
  default_citation_style: 'gb7714',
  citation_density: 'medium',
  auto_save_interval: 30,
};

export const DEFAULT_AUTOPILOT_CONFIG: AutopilotConfig = {
  max_retry_count: 3,
  review_threshold: 75,
  circuit_breaker_limit: 5,
  enable_auto_review: true,
};

export const DEFAULT_SETTINGS: AppSettings = {
  appearance: DEFAULT_APPEARANCE,
  writing_prefs: DEFAULT_WRITING_PREFS,
  autopilot: DEFAULT_AUTOPILOT_CONFIG,
};