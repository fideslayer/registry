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
        Err(failure) => manager_start_failed(stored, &manager_failure_text(&failure)),
    }
    Ok(())
}

/// A run manager request that produced no usable answer, with the trace code its log line carries.
#[derive(Debug, Clone)]
pub(crate) struct ManagerFailure {
    /// What went wrong with the request.
    pub(crate) kind: ManagerFailureKind,
    /// Trace code shared by the error log line and the text stored on the Run.
    pub(crate) trace_id: String,
}

/// Why a run manager request produced no usable answer.
#[derive(Debug, Clone, Copy)]
pub(crate) enum ManagerFailureKind {
    /// The run manager did not answer before the timeout.
    TimedOut,
    /// The run manager could not be contacted.
    Unreachable,
    /// The run manager answered with an error status, or with an unusable body when `status` is `None`.
    Refused {
        /// The HTTP status code of an error answer.
        status: Option<u16>,
    },
}

/// Maps a run manager failure to the text stored on the Run. It names no URL and no raw error text.
pub(crate) fn manager_failure_text(failure: &ManagerFailure) -> String {
    let trace = &failure.trace_id;
    match failure.kind {
        ManagerFailureKind::TimedOut => format!(
            "the run manager did not answer in time, so the result is not confirmed (trace code {trace})"
        ),
        ManagerFailureKind::Unreachable => {
            format!("the run manager could not be reached (trace code {trace})")
        }
        ManagerFailureKind::Refused { status: Some(status) } => format!(
            "the run manager refused the request (HTTP {status}) (trace code {trace})"
        ),
        ManagerFailureKind::Refused { status: None } => format!(
            "the run manager refused the request or gave no usable answer (trace code {trace})"
        ),
    }
}

/// Logs a run manager failure under one new trace code and returns it for the Run report.
fn manager_failure(
    action: &str,
    kind: ManagerFailureKind,
    cause: impl std::fmt::Display,
) -> ManagerFailure {
    let trace_id = ApiError::request_trace_code();
    tracing::error!(action, trace_id = %trace_id, kind = ?kind, cause = %cause, "run manager request failed");
    ManagerFailure { kind, trace_id }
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
            let kind = if error.is_timeout() {
                ManagerFailureKind::TimedOut
            } else {
                ManagerFailureKind::Unreachable
            };
            return Err(manager_failure(action, kind, &error));
        }
    };
    let status = response.status();
    if !status.is_success() {
        let kind = ManagerFailureKind::Refused {
            status: Some(status.as_u16()),
        };
        return Err(manager_failure(action, kind, status));
    }
    response.json::<Value>().await.map_err(|error| {
        let kind = if error.is_timeout() {
            ManagerFailureKind::TimedOut
        } else {
            ManagerFailureKind::Refused { status: None }
        };
        manager_failure(action, kind, &error)
    })
}

/// Marks a run failed because manager startup did not produce a trustworthy run.
fn manager_start_failed(stored: &mut StoredRun, reason: &str) {
    stored.run.status = super::RunStatus::Failed;
    stored.run.report = Some(format!("manager start failed: {reason}"));
    stored.run.finished_at = Some(super::now_iso());
}
