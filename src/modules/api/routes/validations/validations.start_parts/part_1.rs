use axum::http::HeaderMap;

use super::{
    create_stored_run_for_flow, load_environment_settings, load_flow, normalized_system_id,
    require_system_action, required_flow_system_id, save_validation, validation_status,
    CreateRunOptions, Flow, Json, Run, StartValidationRunsRequest, StartValidationRunsResponse,
    StoredRun, Validation, ValidationStatus,
};
use crate::modules::api::service::flows_route_service::access_policy::SystemAction;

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
    let flow_ids = normalize_ids(request.flow_ids, "run trigger requires at least one flow")?;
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

/// Ensures the selected System Environment can supply run context before starting jobs.
pub(crate) fn validate_selected_environment(
    settings: &super::EnvironmentSettings,
    reference: &super::EnvironmentRef,
) -> Result<super::EnvironmentRef, super::ApiError> {
    let environment = settings
        .environments
        .iter()
        .find(|environment| environment.reference == *reference)
        .ok_or_else(|| {
            super::ApiError::BadRequest(format!(
                "system environment '{}:{}' is not configured",
                reference.system_id(),
                reference.key().as_str()
            ))
        })?;
    if environment.prompt.trim().is_empty() {
        return Err(super::ApiError::BadRequest(format!(
            "system environment '{}:{}' is missing prompt",
            reference.system_id(),
            reference.key().as_str()
        )));
    }
    Ok(environment.reference.clone())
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
