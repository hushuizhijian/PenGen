export interface QualityReport {
  project_id: string;
  overall_score: number;
  argument_scores: ArgumentScores;
  citation_coverage: number;
  style_trend: StyleTrendPoint[];
  cliche_results: ClicheResult[];
  section_reports: SectionQualityReport[];
}

export interface ArgumentScores {
  claim_to_evidence: number;
  evidence_to_source: number;
  logic_chain: number;
  source_validity: number;
}

export interface StyleTrendPoint {
  section_title: string;
  section_index: number;
  deviation: number;
}

export interface ClicheResult {
  phrase: string;
  count: number;
  severity: 'low' | 'medium' | 'high';
}

export interface SectionQualityReport {
  section_id: string;
  section_title: string;
  argument_score: number;
  citation_count: number;
  style_deviation: number;
  passed: boolean;
}