use axum::{extract::{Query, State}, Json};
use axum_extra::extract::Multipart;
use serde::Deserialize;
use uuid::Uuid;

use crate::models::{
    AddDocumentRequest, ApiResponse, CreateFolderRequest, DocumentResponse, FolderResponse,
    MoveDocumentRequest, RenameFolderRequest,
};
use crate::state::AppState;

#[derive(Deserialize, Default)]
pub struct ListDocumentsQuery {
    pub folder_id: Option<Uuid>,
}

#[derive(Deserialize, Default)]
pub struct UploadQuery {
    pub folder_id: Option<Uuid>,
}

/// GET /api/knowledge/documents — 获取知识文档（可按 folder_id 过滤）
pub async fn list_documents(
    State(state): State<AppState>,
    Query(query): Query<ListDocumentsQuery>,
) -> Json<ApiResponse<Vec<DocumentResponse>>> {
    let result = match query.folder_id {
        Some(fid) => state.knowledge_service.list_documents_by_folder(&fid).await,
        None => state.knowledge_service.list_documents().await,
    };

    match result {
        Ok(docs) => {
            let resp = docs
                .into_iter()
                .map(|d| DocumentResponse {
                    id: d.id,
                    file_name: d.file_name,
                    file_type: format!("{:?}", d.file_type).to_lowercase(),
                    chunk_count: d.chunk_count,
                    indexed: d.indexed_at.is_some(),
                    folder_id: d.folder_id,
                })
                .collect();
            Json(ApiResponse::ok(resp))
        }
        Err(e) => Json(ApiResponse {
            success: false,
            data: None,
            message: e.to_string(),
        }),
    }
}

/// POST /api/knowledge/documents — 添加知识文档
pub async fn add_document(
    State(state): State<AppState>,
    Json(req): Json<AddDocumentRequest>,
) -> Json<ApiResponse<DocumentResponse>> {
    let file_type =
        pengen_domain::knowledge::value_objects::FileType::from_extension(&req.file_type)
            .unwrap_or(pengen_domain::knowledge::value_objects::FileType::Txt);

    let metadata = pengen_domain::knowledge::value_objects::DocumentMetadata::default();

    match state
        .knowledge_service
        .add_document(req.file_name, req.file_path, file_type, req.content, metadata, req.folder_id)
        .await
    {
        Ok(doc) => Json(ApiResponse::ok(DocumentResponse {
            id: doc.id,
            file_name: doc.file_name,
            file_type: format!("{:?}", doc.file_type).to_lowercase(),
            chunk_count: doc.chunk_count,
            indexed: doc.indexed_at.is_some(),
            folder_id: doc.folder_id,
        })),
        Err(e) => Json(ApiResponse {
            success: false,
            data: None,
            message: e.to_string(),
        }),
    }
}

/// DELETE /api/knowledge/documents/:id — 删除知识文档
pub async fn delete_document(
    State(state): State<AppState>,
    axum::extract::Path(id): axum::extract::Path<Uuid>,
) -> Json<ApiResponse<()>> {
    match state.knowledge_service.delete_document(&id).await {
        Ok(()) => Json(ApiResponse::ok(())),
        Err(e) => Json(ApiResponse {
            success: false,
            data: None,
            message: e.to_string(),
        }),
    }
}

/// POST /api/knowledge/upload — 文件上传入口（可选 ?folder_id=xxx）
pub async fn upload_document(
    State(state): State<AppState>,
    Query(query): Query<UploadQuery>,
    mut multipart: Multipart,
) -> Json<ApiResponse<DocumentResponse>> {
    while let Ok(Some(field)) = multipart.next_field().await {
        let file_name = field
            .file_name()
            .unwrap_or("unknown.bin")
            .to_string();

        let extension = std::path::Path::new(&file_name)
            .extension()
            .and_then(|e| e.to_str())
            .unwrap_or("txt");

        let file_type =
            pengen_domain::knowledge::value_objects::FileType::from_extension(extension)
                .unwrap_or(pengen_domain::knowledge::value_objects::FileType::Txt);

        let bytes = match field.bytes().await {
            Ok(b) => b,
            Err(e) => {
                return Json(ApiResponse {
                    success: false,
                    data: None,
                    message: format!("读取文件内容失败: {}", e),
                });
            }
        };

        let content = match &file_type {
            pengen_domain::knowledge::value_objects::FileType::Txt => {
                String::from_utf8(bytes.to_vec())
                    .unwrap_or_else(|_| "无法以 UTF-8 解码文件内容".to_string())
            }
            pengen_domain::knowledge::value_objects::FileType::Pdf => {
                match pengen_infrastructure::parsers::pdf::parse_pdf_from_bytes(&bytes).await {
                    Ok(text) => text,
                    Err(e) => {
                        return Json(ApiResponse {
                            success: false,
                            data: None,
                            message: format!("PDF 解析失败: {}", e),
                        });
                    }
                }
            }
            pengen_domain::knowledge::value_objects::FileType::Docx => {
                match pengen_infrastructure::parsers::docx::parse_docx_from_bytes(&bytes).await {
                    Ok(text) => text,
                    Err(e) => {
                        return Json(ApiResponse {
                            success: false,
                            data: None,
                            message: format!("DOCX 解析失败: {}", e),
                        });
                    }
                }
            }
            pengen_domain::knowledge::value_objects::FileType::Html => {
                match pengen_infrastructure::parsers::html::parse_html_from_bytes(&bytes).await {
                    Ok(text) => text,
                    Err(e) => {
                        return Json(ApiResponse {
                            success: false,
                            data: None,
                            message: format!("HTML 解析失败: {}", e),
                        });
                    }
                }
            }
        };

        if content.trim().is_empty() {
            return Json(ApiResponse {
                success: false,
                data: None,
                message: "文件内容为空，请检查文件后重试。".to_string(),
            });
        }

        let file_id = Uuid::new_v4();
        let file_path = format!("uploads/{}_{}", file_id, file_name);
        let metadata =
            pengen_domain::knowledge::value_objects::DocumentMetadata::default();

        match state
            .knowledge_service
            .add_document(file_name.clone(), file_path, file_type, content, metadata, query.folder_id)
            .await
        {
            Ok(doc) => {
                return Json(ApiResponse::ok(DocumentResponse {
                    id: doc.id,
                    file_name: doc.file_name,
                    file_type: format!("{:?}", doc.file_type).to_lowercase(),
                    chunk_count: doc.chunk_count,
                    indexed: doc.indexed_at.is_some(),
                    folder_id: doc.folder_id,
                }));
            }
            Err(e) => {
                return Json(ApiResponse {
                    success: false,
                    data: None,
                    message: format!("文档入库失败: {}", e),
                });
            }
        }
    }

    Json(ApiResponse {
        success: false,
        data: None,
        message: "未收到任何文件。请确保请求体为 multipart/form-data 格式，且包含名为 \"file\" 的字段。".to_string(),
    })
}

/// POST /api/knowledge/search — 知识库语义搜索
pub async fn search_documents(
    State(state): State<AppState>,
    Json(body): Json<serde_json::Value>,
) -> Json<ApiResponse<Vec<DocumentResponse>>> {
    let query = body
        .get("query")
        .and_then(|v| v.as_str())
        .unwrap_or("");
    let top_k = body
        .get("top_k")
        .and_then(|v| v.as_u64())
        .unwrap_or(5) as usize;

    if query.trim().is_empty() {
        return Json(ApiResponse {
            success: false,
            data: None,
            message: "搜索关键词不能为空".to_string(),
        });
    }

    match state.knowledge_service.retrieve(query, top_k).await {
        Ok(chunks) => {
            let resp = chunks
                .into_iter()
                .map(|c| DocumentResponse {
                    id: c.id,
                    file_name: format!("分块 {}", c.chunk_index),
                    file_type: "txt".to_string(),
                    chunk_count: 1,
                    indexed: true,
                    folder_id: None,
                })
                .collect();
            Json(ApiResponse::ok(resp))
        }
        Err(e) => Json(ApiResponse {
            success: false,
            data: None,
            message: e.to_string(),
        }),
    }
}

// ── 文件夹 CRUD 处理器 ──

/// GET /api/knowledge/folders — 列出所有文件夹（含文件数量）
pub async fn list_folders(
    State(state): State<AppState>,
) -> Json<ApiResponse<Vec<FolderResponse>>> {
    match state.knowledge_service.list_folders().await {
        Ok(folders) => {
            let mut resp = Vec::new();
            for f in folders {
                let count = state
                    .knowledge_service
                    .list_documents_by_folder(&f.id)
                    .await
                    .map(|docs| docs.len())
                    .unwrap_or(0);
                resp.push(FolderResponse {
                    id: f.id,
                    name: f.name,
                    parent_id: f.parent_id,
                    sort_order: f.sort_order,
                    document_count: count,
                });
            }
            Json(ApiResponse::ok(resp))
        }
        Err(e) => Json(ApiResponse {
            success: false,
            data: None,
            message: e.to_string(),
        }),
    }
}

/// POST /api/knowledge/folders — 创建文件夹
pub async fn create_folder(
    State(state): State<AppState>,
    Json(req): Json<CreateFolderRequest>,
) -> Json<ApiResponse<FolderResponse>> {
    match state.knowledge_service.create_folder(&req.name, req.parent_id).await {
        Ok(folder) => Json(ApiResponse::ok(FolderResponse {
            id: folder.id,
            name: folder.name,
            parent_id: folder.parent_id,
            sort_order: folder.sort_order,
            document_count: 0,
        })),
        Err(e) => Json(ApiResponse {
            success: false,
            data: None,
            message: e.to_string(),
        }),
    }
}

/// PUT /api/knowledge/folders/:id — 重命名文件夹
pub async fn rename_folder(
    State(state): State<AppState>,
    axum::extract::Path(id): axum::extract::Path<Uuid>,
    Json(req): Json<RenameFolderRequest>,
) -> Json<ApiResponse<()>> {
    match state.knowledge_service.rename_folder(&id, &req.name).await {
        Ok(()) => Json(ApiResponse::ok(())),
        Err(e) => Json(ApiResponse {
            success: false,
            data: None,
            message: e.to_string(),
        }),
    }
}

/// DELETE /api/knowledge/folders/:id — 删除文件夹
pub async fn delete_folder(
    State(state): State<AppState>,
    axum::extract::Path(id): axum::extract::Path<Uuid>,
) -> Json<ApiResponse<()>> {
    match state.knowledge_service.delete_folder(&id).await {
        Ok(()) => Json(ApiResponse::ok(())),
        Err(e) => Json(ApiResponse {
            success: false,
            data: None,
            message: e.to_string(),
        }),
    }
}

/// PUT /api/knowledge/documents/:id/move — 将文档移动到文件夹
pub async fn move_document_to_folder(
    State(state): State<AppState>,
    axum::extract::Path(id): axum::extract::Path<Uuid>,
    Json(req): Json<MoveDocumentRequest>,
) -> Json<ApiResponse<()>> {
    match state.knowledge_service.move_document_to_folder(&id, req.folder_id).await {
        Ok(()) => Json(ApiResponse::ok(())),
        Err(e) => Json(ApiResponse {
            success: false,
            data: None,
            message: e.to_string(),
        }),
    }
}