use axum::http::HeaderMap;

use super::{
    load_environment_settings, normalized_system_id, require_system_action, required_flow_system_id,
    save_run_suite, run_suite_status, ApiError, Json, StartRunSuiteRequest,
    StartRunSuiteResponse,
};
use crate::modules::api::service::flows_route_service::access_policy::SystemAction;
use crate::modules::api::service::systems_service::load_system;
pub(crate) use super::run_suites_start_environment::validate_selected_environment;
use super::run_suites_start_response::{run_suite_for_request, stored_runs_from_runs};
use super::run_suites_start_execution::{load_requested_flows, start_runs};

#[path = "flow_ids.rs"]
/// Decodes requested Flow identifiers for a grouped `RunSuite` run.
mod flow_ids;

/// Starts a grouped manual run through the unified trigger endpoint.
#[utoipa::path(
    post,
    path = "/api/v1/run-suites/start",
    request_body = StartRunSuiteRequest,
    responses((status = 200, description = "Started Run Suite runs", body = StartRunSuiteResponse))
)]
pub(crate) async fn start_run_suite_runs(
    super::State(state): super::State<super::Arc<super::AppState>>,
    headers: HeaderMap,
    Json(request): Json<super::StartRunSuiteRequest>,
) -> Result<Json<StartRunSuiteResponse>, super::ApiError> {
    let environment = validate_environment_ref(&state, &request.environment)?;
    let flow_ids = flow_ids::normalize_ids(
        request.flow_ids,
        "run trigger requires at least one flow",
    )?;
    let flows = load_requested_flows(&state, &flow_ids)?;
    let environment_system_id = scoped_environment_system_id(&environment)?;
    for flow in &flows {
        let system_id = required_flow_system_id(flow)?;
        if system_id != environment_system_id {
            return Err(super::ApiError::BadRequest(format!(
                "flow '{}' does not belong to selected system environment '{}'",
                flow.id,
                environment.key().as_str(),
            )));
        }
        require_system_action(&state, &headers, system_id, SystemAction::TriggerRun).await?;
    }

    let runs = start_runs(&state, &flows, &environment).await?;
    let mut run_suite =
        run_suite_for_request(request.change_context, environment.clone(), &flows, &runs);
    run_suite.status = run_suite_status(&run_suite, &stored_runs_from_runs(&runs));
    state.with_db(|db| save_run_suite(db, &run_suite))?;
    Ok(Json(StartRunSuiteResponse {
        run_suite,
        runs,
        flows,
    }))
}

/// Returns the canonical owning System id of a grouped run's Environment.
///
/// A shared Environment (no System id) is rejected here, so a grouped run is always System-scoped.
fn scoped_environment_system_id(
    reference: &super::EnvironmentRef,
) -> Result<String, super::ApiError> {
    normalized_system_id(reference.scoped_system_id().unwrap_or_default())
}

/// Performs the `validate_environment_ref` internal operation.
fn validate_environment_ref(
    state: &super::AppState,
    reference: &super::EnvironmentRef,
) -> Result<super::EnvironmentRef, super::ApiError> {
    scoped_environment_system_id(reference)?;
    let workspace_id = load_system(state, reference.scoped_system_id().unwrap_or_default())?
        .map(|system| system.workspace_id)
        .unwrap_or_default();
    let settings = state.with_db(|db| load_environment_settings(db, &workspace_id))?;
    validate_selected_environment(&settings, reference)
}

#[cfg(test)]
#[path = "tests.rs"]
mod tests;
