use axum::http::HeaderMap;

use super::{
    load_environment_settings, normalized_system_id, require_system_action, required_flow_system_id,
    save_validation, validation_status, ApiError, Json, StartValidationRunsRequest,
    StartValidationRunsResponse,
};
use crate::modules::api::service::flows_route_service::access_policy::SystemAction;
pub(crate) use super::validations_start_environment::validate_selected_environment;
use super::validations_start_response::{validation_for_request, stored_runs_from_runs};
use super::validations_start_execution::{load_requested_flows, start_runs};

#[path = "validations.start_legacy_alias.rs"]
/// Documents the legacy grouped-run `OpenAPI` alias.
mod legacy_alias;
pub(crate) use legacy_alias::__path_start_runs_alias;
#[path = "validations.start_flow_ids.rs"]
/// Decodes requested Flow identifiers for a grouped Validation run.
mod flow_ids;

/// Starts a grouped manual run through the unified trigger endpoint.
#[utoipa::path(
    post,
    path = "/api/v1/validations/start",
    request_body = StartValidationRunsRequest,
    responses((status = 200, description = "Started validation runs", body = StartValidationRunsResponse))
)]
pub(crate) async fn start_validation_runs(
    super::State(state): super::State<super::Arc<super::AppState>>,
    headers: HeaderMap,
    Json(request): Json<super::StartValidationRunsRequest>,
) -> Result<Json<StartValidationRunsResponse>, super::ApiError> {
    let environment = validate_environment_ref(&state, &request.environment)?;
    let flow_ids = flow_ids::normalize_ids(
        request.flow_ids,
        "run trigger requires at least one flow",
    )?;
    let flows = load_requested_flows(&state, &flow_ids)?;
    let environment_system_id = normalized_system_id(environment.system_id())?;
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
    let mut validation =
        validation_for_request(request.change_context, environment.clone(), &flows, &runs);
    validation.status = validation_status(&validation, &stored_runs_from_runs(&runs));
    state.with_db(|db| save_validation(db, &validation))?;
    Ok(Json(StartValidationRunsResponse {
        validation: validation.clone(),
        release_check: validation,
        runs,
        flows,
    }))
}

/// Performs the `validate_environment_ref` internal operation.
fn validate_environment_ref(
    state: &super::AppState,
    reference: &super::EnvironmentRef,
) -> Result<super::EnvironmentRef, super::ApiError> {
    super::normalized_system_id(reference.system_id())?;
    let settings = state.with_db(load_environment_settings)?;
    validate_selected_environment(&settings, reference)
}

#[cfg(test)]
#[path = "validations.start_tests.rs"]
mod tests;
