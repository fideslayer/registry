use std::{collections::HashSet, path::PathBuf};

use axum::http::{header, HeaderMap};

use crate::modules::api::service::{
    authenticated_principal, flows_route_service::access_policy::SystemAction, load_flows,
    load_runs, require_system_action, run_belongs_to_viewable_system,
    runs_lifecycle_service::artifact_upload_controller::lookup::uploading_run_ids,
    verified_gateway_principal, ApiError, AppState,
};

use super::record_lookup::recorded_artifact_file;

/// Rejects a request without a valid sign-in, before any artifact is looked up.
///
/// A bearer goes to Auth Service (or scoped token verification). Without one, only the signed
/// gateway context is accepted.
pub(super) async fn require_caller(state: &AppState, headers: &HeaderMap) -> Result<(), ApiError> {
    if !headers.contains_key(header::AUTHORIZATION) {
        return verified_gateway_principal(state, headers).map(|_principal| ());
    }
    authenticated_principal(headers, &state.client, &state.settings.user_management)
        .await
        .map(|_principal| ())
}

/// Resolves an artifact recorded by a run of a system that the caller can view.
///
/// Unrecorded paths and artifacts of other workspaces both return 404, so a caller cannot probe them.
pub(super) async fn viewable_artifact_file(
    state: &AppState,
    headers: &HeaderMap,
    path: &str,
    relative: &std::path::Path,
) -> Result<PathBuf, ApiError> {
    let (runs, flows, uploaders) = state.with_db(|db| {
        Ok((load_runs(db)?, load_flows(db)?, uploading_run_ids(db, path)?))
    })?;
    let mut refused = HashSet::new();
    for stored in &runs {
        let file = recorded_artifact_file([stored], path).or_else(|| {
            uploaders
                .contains(&stored.run.id)
                .then(|| state.settings.artifacts_dir.join(relative))
        });
        let Some(file) = file else { continue };
        let Some(system_id) = run_belongs_to_viewable_system(&stored.run, &flows) else {
            continue;
        };
        if refused.contains(&system_id) {
            continue;
        }
        match require_system_action(state, headers, &system_id, SystemAction::ViewSystem).await {
            Ok(()) => return Ok(file),
            Err(ApiError::Forbidden) => {
                refused.insert(system_id);
            }
            Err(error) => return Err(error),
        }
    }
    Err(ApiError::NotFound)
}
