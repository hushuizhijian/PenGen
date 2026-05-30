export interface DocumentItem {
  id: string;
  file_name: string;
  file_path: string;
  file_type: string;
  chunk_count: number;
  indexed: boolean;
  file_size?: number;
  uploaded_at?: string;
  folder_id?: string;
}

export interface AddDocumentInput {
  file_name: string;
  file_path: string;
  file_type: string;
  content: string;
  folder_id?: string;
}

export interface SearchResult {
  chunk_id: string;
  document_id: string;
  content: string;
  score: number;
  source_file: string;
  page_ref?: string;
}

export interface SearchInput {
  query: string;
  top_k?: number;
}

// ── 知识库文件夹类型 ──

export interface FolderItem {
  id: string;
  name: string;
  parent_id: string | null;
  sort_order: number;
  document_count: number;
}

export interface CreateFolderInput {
  name: string;
  parent_id?: string | null;
}

export interface RenameFolderInput {
  name: string;
}

export interface MoveDocumentInput {
  folder_id: string | null;
}

// ── 知识广场链接类型 ──

export interface ProjectLinkItem {
  id: string;
  resource_id: string;
  resource_name: string;
  link_type: string;
  created_at: string;
}

export interface CreateProjectLinkInput {
  resource_id: string;
  resource_name?: string;
  link_type: string;
}

export interface StyleTemplateItem {
  id: string;
  name: string;
  description: string;
}

export interface PromptTemplateItem {
  id: string;
  name: string;
  description: string;
}