use axum::http::HeaderMap;
use serde_json::Value;

use super::{manager_start_payload, AppState, Flow, StoredRun};
use crate::modules::api::service::{
    load_environment_settings, load_reports,
    runs_status::{merge_from_manager, status_from_current},
    ApiError,
};

/// Calls the runtime manager start endpoint and merges its response.
#[expect(
    dead_code,
    reason = "managed remote execution remains unavailable while the runtime is WIP"
)]
pub(crate) async fn start_manager_run(
    state: &AppState,
    flow: &Flow,
    stored: &mut StoredRun,
) -> Result<(), ApiError> {
    let (environment_settings, reports) =
        state.with_db(|db| Ok((load_environment_settings(db)?, load_reports(db)?)))?;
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
        Err(error) => manager_start_failed(stored, &error.to_string()),
    }
    Ok(())
}

/// Marks a run failed because manager startup did not produce a trustworthy run.
fn manager_start_failed(stored: &mut StoredRun, reason: &str) {
    stored.run.status = super::RunStatus::Failed;
    stored.run.report = Some(format!("manager start failed: {reason}"));
    stored.run.finished_at = Some(super::now_iso());
}
