use std::path::{Component, Path, PathBuf};

use axum::response::IntoResponse;

use super::{
    header, load_runs, ApiError, AppState, Arc, AxumPath, Body, HeaderMap, Response, State,
    StoredRun, Value,
};

/// Artifact operation for the product API server.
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
    let relative = safe_relative_artifact_path(&path)?;
    let configured_path = state.settings.artifacts_dir.join(&relative);
    let full_path = if configured_path.is_file() {
        configured_path
    } else {
        let mut db = state.lock_db()?;
        let runs = load_runs(&mut db)?;
        drop(db);
        recorded_artifact_file(&runs, &path).ok_or(ApiError::NotFound)?
    };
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

/// Returns a safe path relative to the API artifact root.
fn safe_relative_artifact_path(path: &str) -> Result<PathBuf, ApiError> {
    let mut relative = PathBuf::new();
    for component in Path::new(path).components() {
        match component {
            Component::Normal(value) => relative.push(value),
            Component::CurDir => {}
            Component::ParentDir | Component::RootDir | Component::Prefix(_) => {
                return Err(ApiError::BadRequest(
                    "artifact path must stay inside the artifacts directory".to_string(),
                ));
            }
        }
    }
    Ok(relative)
}

/// Finds a concrete file reported by a stored runtime artifact URL.
pub(crate) fn recorded_artifact_file(runs: &[StoredRun], path: &str) -> Option<PathBuf> {
    let expected_url = format!("/artifacts/{path}");
    runs.iter()
        .flat_map(run_artifacts)
        .find(|artifact| artifact.get("url").and_then(Value::as_str) == Some(&expected_url))
        .and_then(|artifact| artifact.get("path").and_then(Value::as_str))
        .and_then(recorded_path_candidate)
}

/// Maps a runtime-recorded artifact path to a local API-readable file.
fn recorded_path_candidate(recorded: &str) -> Option<PathBuf> {
    let direct = PathBuf::from(recorded);
    if direct.is_file() {
        return Some(direct);
    }
    recorded
        .strip_prefix("/artifacts/")
        .map(|relative| PathBuf::from("data/artifacts").join(relative))
        .filter(|path| path.is_file())
}

/// Returns the artifact list from a stored runtime snapshot.
fn run_artifacts(stored: &StoredRun) -> Vec<&Value> {
    stored
        .manager_current
        .as_ref()
        .and_then(|value| value.get("artifacts"))
        .or_else(|| {
            stored
                .manager_last_result
                .as_ref()
                .and_then(|value| value.get("container")?.get("artifacts"))
        })
        .and_then(Value::as_array)
        .map(|items| items.iter().collect())
        .unwrap_or_default()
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
