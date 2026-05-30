export interface ProjectItem {
  id: string;
  title: string;
  abstract?: string;
  keywords?: string;
  discipline?: string;
  citation_style: string;
  target_word_count: number;
  current_word_count: number;
  status: string;
  created_at?: string;
  updated_at?: string;
}

export interface CreateProjectInput {
  title: string;
  citation_style: string;
  target_word_count: number;
  discipline?: string;
  abstract?: string;
  keywords?: string;
}

export interface OutlineNode {
  id: string;
  project_id?: string;
  title: string;
  level: number;
  parent_id: string | null;
  argument_summary?: string;
  estimated_citations?: number;
  sort_order?: number;
  status: string;
  content: string | null;
  current_word_count?: number;
  citation_count?: number;
  children?: OutlineNode[];
}