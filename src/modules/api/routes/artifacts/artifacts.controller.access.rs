use std::{collections::HashSet, path::PathBuf, sync::OnceLock};

use axum::http::{header, HeaderMap};
use opentelemetry::{global, metrics::Counter, KeyValue};

use crate::modules::api::service::{
    authenticated_principal, flows_route_service::access_policy::SystemAction, load_flows_by_ids,
    require_system_action, run_belongs_to_viewable_system,
    runs_lifecycle_service::artifact_upload_controller::{
        lookup::uploading_run_ids, request::UPLOAD_PREFIX,
    },
    verified_gateway_principal, ApiError, AppState, StoredRun,
};

use super::record_lookup::recorded_artifact_file;

/// Counts artifact reads refused for want of a sign-in, on the global meter.
/// The counter binds the meter of its first call, so call it only after telemetry init.
fn refused_reads() -> &'static Counter<u64> {
    static REFUSED: OnceLock<Counter<u64>> = OnceLock::new();
    REFUSED.get_or_init(|| {
        global::meter("fideslayer-registry")
            .u64_counter("registry.artifact.read.refused")
            .with_description("Artifact reads refused by the sign-in check")
            .build()
    })
}

/// Rejects a request without a valid sign-in, before any artifact is looked up.
///
/// A bearer goes to Auth Service (or scoped token verification). Without one, only the signed
/// gateway context is accepted.
pub(super) async fn require_caller(state: &AppState, headers: &HeaderMap) -> Result<(), ApiError> {
    let caller = if headers.contains_key(header::AUTHORIZATION) {
        authenticated_principal(headers, &state.client, &state.settings.user_management)
            .await
            .map(|_principal| ())
    } else {
        verified_gateway_principal(state, headers).map(|_principal| ())
    };
    // One event and one count per refused read. Neither names a path, token or secret.
    caller.inspect_err(|_| {
        tracing::warn!(reason = "sign_in_refused", "artifact read refused");
        refused_reads().add(1, &[KeyValue::new("reason", "sign_in_refused")]);
    })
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
        let uploaders = uploading_run_ids(db, path)?;
        let runs = runs_recording_artifact(db, path, &uploaders)?;
        let flow_ids: Vec<String> = runs.iter().map(|stored| stored.run.flow_id.clone()).collect();
        let flows = load_flows_by_ids(db, &flow_ids)?;
        Ok((runs, flows, uploaders))
    })?;
    let mut checked = HashSet::new();
    for stored in &runs {
        let file = recorded_artifact_file([stored], path).or_else(|| {
            uploaders
                .contains(&stored.run.id)
                .then(|| state.settings.artifacts_dir.join(relative))
        });
        let Some(file) = file else { continue };
        // A run whose flow is deleted or has no system is not viewable, so it is skipped.
        let Some(system_id) = run_belongs_to_viewable_system(&stored.run, &flows) else {
            continue;
        };
        if !checked.insert(system_id.clone()) {
            continue;
        }
        match require_system_action(state, headers, &system_id, SystemAction::ViewSystem).await {
            Ok(()) => return Ok(file),
            Err(ApiError::Forbidden) => {
                tracing::debug!(system_id = %system_id, "artifact run skipped: system not viewable");
            }
            Err(error) => return Err(error),
        }
    }
    Err(ApiError::NotFound)
}

/// Loads the runs that uploaded an artifact, or that record its URL, newest first.
///
/// An uploaded file is looked up only by its owning run. An older runtime file is matched by its
/// recorded URL.
/// shortcut: an older runtime file is matched by the URL text inside the stored JSON, so a path that
/// JSON escapes would miss its run. Artifact paths are validated first; upgrade to a JSONB containment
/// query if those paths widen.
fn runs_recording_artifact(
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
