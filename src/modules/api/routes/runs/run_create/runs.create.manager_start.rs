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
    match manager_json(
        state
            .client
            .post(format!("{}/start", state.settings.manager_base_url))
            // Starting a run can include an image pull. The run manager sets no limit of its own and no
            // cold start was measured, so 120 s is a chosen margin over the shared client's 30 s, not a measurement.
            .timeout(Duration::from_secs(120))
            .json(&manager_start),
        "start",
    )
    .await
    {
        Ok(body) => {
            stored.manager_current = body.get("current").cloned();
            let status = status_from_current(stored.manager_current.as_ref());
            merge_from_manager(stored, &status);
        }
        Err(failure) => manager_start_failed(stored, manager_failure_text(failure)),
    }
    Ok(())
}

/// Why a run manager request produced no usable answer.
#[derive(Debug, Clone, Copy)]
pub(crate) enum ManagerFailure {
    /// The run manager did not answer before the timeout.
    TimedOut,
    /// The run manager could not be contacted.
    Unreachable,
    /// The run manager answered with an error or an unusable body.
    Refused,
}

/// Maps a run manager failure to the text stored on the Run.
pub(crate) const fn manager_failure_text(failure: ManagerFailure) -> &'static str {
    match failure {
        ManagerFailure::TimedOut => {
            "the run manager did not answer in time, so the result is not confirmed"
        }
        ManagerFailure::Unreachable => "the run manager could not be reached",
        ManagerFailure::Refused => "the run manager refused the request or gave no usable answer",
    }
}

/// Sends a run manager request with trace headers and reads its JSON answer.
pub(crate) async fn manager_json(
    request: reqwest::RequestBuilder,
    action: &str,
) -> Result<Value, ManagerFailure> {
    let mut trace_headers = HeaderMap::new();
    crate::telemetry::inject_current_context(&mut trace_headers);
    let response = match request.headers(trace_headers).send().await {
        Ok(response) => response,
        Err(error) => {
            tracing::error!(action, error = %error, "run manager request failed");
            return Err(if error.is_timeout() {
                ManagerFailure::TimedOut
            } else {
                ManagerFailure::Unreachable
            });
        }
    };
    let status = response.status();
    if !status.is_success() {
        tracing::error!(action, status = %status, "run manager request failed");
        return Err(ManagerFailure::Refused);
    }
    response.json::<Value>().await.map_err(|error| {
        tracing::error!(action, error = %error, "run manager request failed");
        if error.is_timeout() {
            ManagerFailure::TimedOut
        } else {
            ManagerFailure::Refused
        }
    })
}

/// Marks a run failed because manager startup did not produce a trustworthy run.
fn manager_start_failed(stored: &mut StoredRun, reason: &str) {
    stored.run.status = super::RunStatus::Failed;
    stored.run.report = Some(format!("manager start failed: {reason}"));
    stored.run.finished_at = Some(super::now_iso());
}
