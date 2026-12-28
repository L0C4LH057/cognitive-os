use axum::{
    extract::{Multipart, Path, State},
    Json,
};
use serde::Deserialize;
use serde_json::{json, Value};
use std::path::PathBuf;
use std::sync::Arc;
use uuid::Uuid;

use crate::auth::AuthUser;
use crate::db::repo;
use crate::error::{AppError, AppResult};
use crate::ingestion;
use crate::state::AppState;

/// Sanitize uploaded filename to prevent path traversal attacks.
fn safe_filename(raw: &str) -> String {
    let base = std::path::Path::new(raw)
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or("upload.txt");
    let cleaned: String = base
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_') {
                c
            } else {
                '_'
            }
        })
        .collect();
    if cleaned.is_empty() {
        "upload.txt".into()
    } else {
        cleaned.chars().take(180).collect()
    }
}

pub async fn upload_file(
    State(state): State<Arc<AppState>>,
    user: AuthUser,
    mut multipart: Multipart,
) -> AppResult<Json<Value>> {
    let _ = repo::ensure_user(&state.db, &user.id, &user.email);

    let mut uploaded: Option<(String, String, Vec<u8>)> = None;
    while let Some(field) = multipart
        .next_field()
        .await
        .map_err(|e| AppError::BadRequest(format!("Invalid multipart payload: {e}")))?
    {
        if field.name() == Some("file") {
            let original = field.file_name().unwrap_or("upload.txt").to_string();
            let mime = field.content_type().unwrap_or("application/octet-stream").to_string();
            let data = field
                .bytes()
                .await
                .map_err(|e| AppError::BadRequest(format!("Failed reading upload: {e}")))?;
            if data.len() > state.config.max_file_size_bytes {
                return Err(AppError::BadRequest("File exceeds maximum allowed size".into()));
            }
            uploaded = Some((original, mime, data.to_vec()));
            break;
        }
    }

    let (original_name, mime_type, bytes) =
        uploaded.ok_or_else(|| AppError::BadRequest("Missing 'file' field".into()))?;

    let file_id = Uuid::new_v4().to_string();
    let safe_name = safe_filename(&original_name);
    let stored_name = format!("{file_id}_{safe_name}");
    let storage_key = format!("users/{}/files/{}/{}", user.id, file_id, safe_name);
    let storage_path: PathBuf = state.config.uploads_dir.join(&storage_key);

    if let Some(parent) = storage_path.parent() {
        tokio::fs::create_dir_all(parent).await?;
    }
    tokio::fs::write(&storage_path, &bytes).await?;

    let file_type = std::path::Path::new(&safe_name)
        .extension()
        .and_then(|s| s.to_str())
        .unwrap_or("txt")
        .to_lowercase();

    repo::create_source_file(
        &state.db,
        &file_id,
        &user.id,
        &stored_name,
        &original_name,
        &file_type,
        &mime_type,
        bytes.len() as i64,
        &storage_key,
    )?;

    let st = state.clone();
    let uid = user.id.clone();
    let fid = file_id.clone();
    let orig = original_name.clone();
    tokio::spawn(async move {
        if let Err(e) = ingestion::run_pipeline(st, uid, fid, storage_path, orig).await {
            tracing::warn!(error = %e, "background ingestion failed");
        }
    });

    Ok(Json(json!({
        "file_id": file_id,
        "filename": original_name,
        "status": "queued",
        "message": "File saved to immutable Drawer and queued for compilation.",
    })))
}

#[derive(Deserialize)]
pub struct TextIngestRequest {
    pub text: String,
    pub title: Option<String>,
}

pub async fn ingest_text(
    State(state): State<Arc<AppState>>,
    user: AuthUser,
    Json(req): Json<TextIngestRequest>,
) -> AppResult<Json<Value>> {
    if req.text.trim().len() < 15 {
        return Err(AppError::BadRequest("Text must be at least 15 characters".into()));
    }
    let _ = repo::ensure_user(&state.db, &user.id, &user.email);

    let file_id = Uuid::new_v4().to_string();
    let original_name = req
        .title
        .as_deref()
        .map(|t| format!("{}.md", safe_filename(t)))
        .unwrap_or_else(|| format!("note_{}.md", &file_id[..8]));
    let storage_key = format!("users/{}/files/{}/{}", user.id, file_id, original_name);
    let storage_path = state.config.uploads_dir.join(&storage_key);

    if let Some(parent) = storage_path.parent() {
        tokio::fs::create_dir_all(parent).await?;
    }
    tokio::fs::write(&storage_path, req.text.as_bytes()).await?;

    repo::create_source_file(
        &state.db,
        &file_id,
        &user.id,
        &original_name,
        &original_name,
        "md",
        "text/markdown",
        req.text.len() as i64,
        &storage_key,
    )?;

    let summary = ingestion::run_pipeline(state, user.id, file_id.clone(), storage_path, original_name)
        .await
        .map_err(AppError::BadRequest)?;

    Ok(Json(json!({
        "file_id": summary.file_id,
        "status": "done",
        "domain": summary.domain,
        "fact_count": summary.facts_extracted,
        "facts_updated": summary.facts_updated,
        "facts_reinforced": summary.facts_reinforced,
        "node_count": summary.nodes_created,
        "edge_count": summary.edges_created,
        "tunnel_count": summary.tunnels_discovered,
        "insights_created": summary.insights_created,
    })))
}

pub async fn get_status(
    State(state): State<Arc<AppState>>,
    user: AuthUser,
    Path(file_id): Path<String>,
) -> AppResult<Json<Value>> {
    let rec = repo::get_source_file(&state.db, &file_id, &user.id)?
        .ok_or_else(|| AppError::NotFound("File not found".into()))?;
    Ok(Json(json!({
        "id": rec.id,
        "file_id": rec.id,
        "filename": rec.original_name,
        "status": rec.status,
        "domain": rec.domain,
        "classification_confidence": rec.classification_confidence,
        "fact_count": rec.fact_count,
        "node_count": rec.node_count,
        "edge_count": rec.edge_count,
        "tunnel_count": rec.tunnel_count,
        "error": rec.error_message,
        "error_message": rec.error_message,
        "processed_at": rec.processed_at,
    })))
}

pub async fn get_history(
    State(state): State<Arc<AppState>>,
    user: AuthUser,
) -> AppResult<Json<Value>> {
    let files = repo::list_source_files(&state.db, &user.id, 100)?;
    let items: Vec<Value> = files
        .into_iter()
        .map(|f| {
            json!({
                "id": f.id,
                "filename": f.original_name,
                "domain": f.domain,
                "status": f.status,
                "fact_count": f.fact_count,
                "node_count": f.node_count,
                "edge_count": f.edge_count,
                "tunnel_count": f.tunnel_count,
                "size_bytes": f.size_bytes,
                "error_message": f.error_message,
                "processed_at": f.processed_at,
                "created_at": f.created_at,
            })
        })
        .collect();
    Ok(Json(Value::Array(items)))
}
