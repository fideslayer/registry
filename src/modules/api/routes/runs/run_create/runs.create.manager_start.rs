use std::time::Duration;

use axum::http::HeaderMap;
use serde_json::Value;

use super::{manager_start_payload, AppState, Flow, StoredRun};
use crate::modules::api::service::{
    load_environment_settings, load_reports, systems_service::load_system,
    runs_status::{merge_from_manager, status_from_current},
    ApiError,
};

/// Calls the runtime manager start endpoint and merges its response.
pub(crate) async fn start_manager_run(
    state: &AppState,
    flow: &Flow,
    stored: &mut StoredRun,
) -> Result<(), ApiError> {
    // A Run resolves environments from its System's workspace: the shared defaults are per workspace.
    let workspace_id = match flow.system_id.as_deref() {
        Some(system_id) => load_system(state, system_id)?.map(|system| system.workspace_id),
        None => None,
    }
    .unwrap_or_default();
    let (environment_settings, reports) = state.with_db(|db| {
        Ok((
            load_environment_settings(db, &workspace_id)?,
            load_reports(db)?,
        ))
    })?;
    let manager_start = manager_start_payload(
        flow,
        &stored.run,
        &environment_settings,
        &reports,
        &state.settings.api_base_url,
    )?;
    let mut trace_headers = HeaderMap::new();
    crate::telemetry::inject_current_context(&mut trace_headers);
    match state
        .client
        .post(format!("{}/start", state.settings.manager_base_url))
        // Starting a run can include an image pull. The run manager sets no limit of its own and no
        // cold start was measured, so 120 s is a chosen margin over the shared client's 30 s, not a measurement.
        .timeout(Duration::from_secs(120))
        .headers(trace_headers)
        .json(&manager_start)
        .send()
        .await
    {
        Ok(response) if response.status().is_success() => {
            let body: Value = response.json().await?;
            stored.manager_current = body.get("current").cloned();
            let status = status_from_current(stored.manager_current.as_ref());
            merge_from_manager(stored, &status);
        }
        Ok(response) => manager_start_failed(stored, &format!("HTTP {}", response.status())),
        Err(error) => {
            tracing::error!(error = %error, "run manager start request failed");
            let reason = if error.is_timeout() {
                "the run manager did not answer in time"
            } else {
                "the run manager could not be reached"
            };
            manager_start_failed(stored, reason);
        }
    }
    Ok(())
}

/// Marks a run failed because manager startup did not produce a trustworthy run.
fn manager_start_failed(stored: &mut StoredRun, reason: &str) {
    stored.run.status = super::RunStatus::Failed;
    stored.run.report = Some(format!("manager start failed: {reason}"));
    stored.run.finished_at = Some(super::now_iso());
}
