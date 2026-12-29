use std::path::PathBuf;

use serde_json::Value;

use crate::modules::api::service::{
    runs_lifecycle_service::artifact_upload_controller::request::UPLOAD_PREFIX, ApiError, StoredRun,
};

/// Finds a concrete file reported by a stored runtime artifact URL.
pub(crate) fn recorded_artifact_file<'run>(
    runs: impl IntoIterator<Item = &'run StoredRun>,
    path: &str,
) -> Option<PathBuf> {
    let expected_url = format!("/artifacts/{path}");
    runs.into_iter()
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
        .map_or_default(|items| items.iter().collect())
}

/// Loads the runs that uploaded an artifact, or that record its URL, newest first.
///
/// An uploaded file is looked up only by its owning run. An older runtime file is matched by its
/// recorded URL.
/// shortcut: an older runtime file is matched by the URL text inside the stored JSON, so a path that
/// JSON escapes would miss its run. Artifact paths are validated first; upgrade to a JSONB containment
/// query if those paths widen.
pub(super) fn runs_recording_artifact(
    db: &mut postgres::Client,
    path: &str,
    uploaders: &[String],
) -> Result<Vec<StoredRun>, ApiError> {
    let rows = if path.starts_with(UPLOAD_PREFIX) {
        db.query(
            "SELECT data FROM runs WHERE deleted_at IS NULL AND id = ANY($1) ORDER BY created_at DESC",
            &[&uploaders],
        )?
    } else {
        let quoted_url = format!("\"/artifacts/{path}\"");
        db.query(
            "SELECT data FROM runs WHERE deleted_at IS NULL AND strpos(data::text, $1) > 0 \
             ORDER BY created_at DESC",
            &[&quoted_url],
        )?
    };
    rows.iter()
    .map(|row| {
        let data: String = row.try_get(0)?;
        serde_json::from_str(&data).map_err(ApiError::from)
    })
    .collect()
}
