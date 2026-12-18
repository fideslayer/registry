use std::path::PathBuf;

use serde_json::Value;

use crate::modules::api::service::StoredRun;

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
