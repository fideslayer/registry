use std::{path::Path, sync::Arc};

use axum::{extract::State, response::IntoResponse};

use super::super::{header, ApiError, AppState, AxumPath, Body, HeaderMap, Response};
use super::access::{require_caller, viewable_artifact_file};
use super::path_validation::safe_relative_artifact_path;
use crate::modules::api::service::runs_lifecycle_service::artifact_upload_controller::lookup::uploaded_artifact_bytes;

/// Reads one artifact recorded by a run of a system in the caller's workspace.
#[utoipa::path(
    get,
    path = "/artifacts/{path}",
    params(("path" = String, Path, description = "Recorded artifact path")),
    responses(
        (status = 200, description = "Artifact bytes"),
        (status = 401, description = "No valid sign-in"),
        (status = 404, description = "Artifact not found in a workspace the caller can view")
    )
)]
pub(crate) async fn artifact(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    AxumPath(path): AxumPath<String>,
) -> Result<Response, ApiError> {
    require_caller(&state, &headers).await?;
    let relative = safe_relative_artifact_path(&path)?;
    let file = viewable_artifact_file(&state, &headers, &path, &relative).await?;
    if let Some(response) = stored_upload(&state, &path)? {
        return Ok(response);
    }
    artifact_response(&file).await
}

/// Builds the HTTP response for one resolved artifact file.
pub(crate) async fn artifact_response(full_path: &Path) -> Result<Response, ApiError> {
    let bytes = tokio::fs::read(full_path).await.map_err(|error| match error.kind() {
        std::io::ErrorKind::NotFound => ApiError::NotFound,
        _ => ApiError::from(error),
    })?;
    Ok(bytes_response(full_path, bytes))
}

/// The response for an uploaded file kept in the database, if `path` names one.
pub(crate) fn stored_upload(state: &AppState, path: &str) -> Result<Option<Response>, ApiError> {
    let bytes = state.with_db(|db| uploaded_artifact_bytes(db, path))?;
    Ok(bytes.map(|bytes| bytes_response(Path::new(path), bytes)))
}

/// Serves `bytes` with the content type of the extension of `name`.
fn bytes_response(name: &Path, bytes: Vec<u8>) -> Response {
    let mut headers = HeaderMap::new();
    if let Some(content_type) = content_type_for(name) {
        headers.insert(
            header::CONTENT_TYPE,
            content_type.parse().expect("valid content type"),
        );
    }
    (headers, Body::from(bytes)).into_response()
}

/// Determines a response content type from an artifact file extension.
fn content_type_for(path: &Path) -> Option<&'static str> {
    match path.extension().and_then(|extension| extension.to_str()) {
        Some("html") => Some("text/html; charset=utf-8"),
        Some("json") => Some("application/json"),
        Some("jsonl") => Some("application/x-ndjson"),
        Some("zip") => Some("application/zip"),
        Some("log" | "txt") => Some("text/plain; charset=utf-8"),
        Some("png") => Some("image/png"),
        Some("jpg" | "jpeg") => Some("image/jpeg"),
        Some("webm") => Some("video/webm"),
        _ => None,
    }
}
