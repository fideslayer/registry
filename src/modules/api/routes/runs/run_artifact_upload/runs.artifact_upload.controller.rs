use std::sync::Arc;

use axum::{
    extract::{Path as AxumPath, State},
    http::HeaderMap,
    Json,
};

use crate::modules::api::service::{
    flows_route_service::access_policy::SystemAction,
    runs_lifecycle_authorized_access::load_authorized_run, ApiError, AppState,
};

#[path = "runs.artifact_upload.request.rs"]
/// Upload request and response types, and the size limits.
pub(crate) mod request;
#[path = "runs.artifact_upload.rules.rs"]
/// Checks an upload against the allow lists and size cap.
pub(crate) mod rules;
#[path = "runs.artifact_upload.store.rs"]
/// Stores uploaded run files and their metadata.
pub(crate) mod store;
#[path = "runs.artifact_upload.lookup.rs"]
/// Reads uploaded run files for evidence and signed links.
pub(crate) mod lookup;

use request::{UploadRunArtifactRequest, UploadedRunArtifact};

/// Stores one file as evidence of a ready `local_agent` Run, before its result is submitted.
///
/// Send JSON `{kind, name, content_type, data_base64}`. `name` is the planned artifact `title`.
/// Kind `video` takes `video/webm` or `video/mp4` up to 23 MiB; other files take up to 5 MiB. Put
/// the returned `url` in the `evidence` of the step that the plan names.
#[utoipa::path(
    post,
    path = "/api/v1/runs/{run_id}/artifacts",
    params(("run_id" = String, Path, description = "Persisted Run identifier")),
    request_body = UploadRunArtifactRequest,
    responses(
        (status = 200, description = "Stored run artifact", body = UploadedRunArtifact),
        (status = 400, description = "Run is not a ready local_agent Run, or the file is not allowed"),
        (status = 409, description = "Run already has a result"),
        (status = 413, description = "File is larger than the upload limit")
    )
)]
pub(crate) async fn upload_run_artifact(
    State(state): State<Arc<AppState>>,
    AxumPath(run_id): AxumPath<String>,
    headers: HeaderMap,
    Json(request): Json<UploadRunArtifactRequest>,
) -> Result<Json<UploadedRunArtifact>, ApiError> {
    load_authorized_run(&state, &headers, &run_id, SystemAction::TriggerRun).await?;
    Ok(Json(upload_run_artifact_state(&state, &run_id, request)?))
}

/// Stores one upload for an open ready `local_agent` Run in one transaction, under a row lock on the Run.
pub(crate) fn upload_run_artifact_state(
    state: &AppState,
    run_id: &str,
    request: UploadRunArtifactRequest,
) -> Result<UploadedRunArtifact, ApiError> {
    state.with_db(|db| {
        db.batch_execute("BEGIN")?;
        let outcome = store::upload_locked(db, &state.settings.artifacts_dir, run_id, request);
        db.batch_execute(if outcome.is_ok() { "COMMIT" } else { "ROLLBACK" })?;
        outcome
    })
}
