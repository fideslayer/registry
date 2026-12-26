use std::{path::Path, sync::Arc};

use axum::{response::IntoResponse, extract::State};

use super::super::{header, load_runs, ApiError, AppState, AxumPath, Body, HeaderMap, Response};
use crate::modules::api::service::runs_lifecycle_service::artifact_upload_controller::lookup::uploaded_artifact_bytes;
use super::{path_validation::safe_relative_artifact_path, record_lookup::recorded_artifact_file};

/// Reads one artifact from the configured root or a recorded runtime location.
#[utoipa::path(
    get,
    path = "/artifacts/{path}",
    params(("path" = String, Path, description = "Recorded artifact path")),
    responses(
        (status = 200, description = "Artifact bytes"),
        (status = 404, description = "Artifact not found")
    )
)]
pub(crate) async fn artifact(
    State(state): State<Arc<AppState>>,
    AxumPath(path): AxumPath<String>,
) -> Result<Response, ApiError> {
    read_artifact(&state, &path).await
}

/// Reads one artifact bytes for a request that is already authorized.
pub(crate) async fn read_artifact(state: &AppState, path: &str) -> Result<Response, ApiError> {
    let relative = safe_relative_artifact_path(path)?;
    if let Some(response) = stored_upload(state, path)? {
        return Ok(response);
    }
    let configured_path = state.settings.artifacts_dir.join(&relative);
    let full_path = if configured_path.is_file() {
        configured_path
    } else {
        let runs = state.with_db(load_runs)?;
        recorded_artifact_file(&runs, path).ok_or(ApiError::NotFound)?
    };
    artifact_response(&full_path).await
}

/// Builds the HTTP response for one resolved artifact file.
pub(crate) async fn artifact_response(full_path: &Path) -> Result<Response, ApiError> {
    let bytes = tokio::fs::read(full_path).await?;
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
        Some("mp4") => Some("video/mp4"),
        _ => None,
    }
}
