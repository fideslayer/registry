use std::path::Path;

use axum::response::IntoResponse;

use super::{header, ApiError, AppState, Arc, AxumPath, Body, HeaderMap, PathBuf, Response, State};

/// Artifact operation for the product API server.
pub(crate) async fn artifact(
    State(state): State<Arc<AppState>>,
    AxumPath(path): AxumPath<String>,
) -> Result<Response, ApiError> {
    let relative = PathBuf::from(path);
    if relative
        .components()
        .any(|component| matches!(component, std::path::Component::ParentDir))
    {
        return Err(ApiError::BadRequest(
            "artifact path cannot contain ..".to_string(),
        ));
    }
    let full_path = state.settings.artifacts_dir.join(relative);
    if !full_path.is_file() {
        return Err(ApiError::NotFound);
    }
    let bytes = tokio::fs::read(&full_path).await?;
    let mut headers = HeaderMap::new();
    if let Some(content_type) = content_type_for(&full_path) {
        headers.insert(
            header::CONTENT_TYPE,
            content_type.parse().expect("valid content type"),
        );
    }
    Ok((headers, Body::from(bytes)).into_response())
}

/// Content type for operation for the product API server.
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
