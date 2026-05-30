export type AutopilotPhase =
  | 'outline_generation'
  | 'section_writing'
  | 'output'
  | 'paused'
  | 'completed'
  | 'error';

export interface AutopilotSession {
  id: string;
  project_id: string;
  status: string;
  current_phase: AutopilotPhase;
  current_section_id: string | null;
  token_used: number;
  error_count: number;
  progress: number;
}

export interface SSEEvent {
  type:
    | 'phase_change'
    | 'section_start'
    | 'section_progress'
    | 'section_complete'
    | 'citation_match'
    | 'review_result'
    | 'error'
    | 'checkpoint';
  data: SSEEventData;
}

export interface SSEEventData {
  phase?: string;
  section_id?: string;
  section_title?: string;
  target_words?: number;
  current_words?: number;
  percent?: number;
  words?: number;
  citations_matched?: number;
  quality_score?: number;
  text?: string;
  source?: string;
  passed?: boolean;
  score?: number;
  issues?: string[];
  message?: string;
  retry_count?: number;
}

export interface LogEntry {
  id: string;
  timestamp: string;
  message: string;
  level: 'info' | 'warn' | 'error';
}