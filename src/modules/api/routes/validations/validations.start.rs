use axum::http::HeaderMap;

use super::{
    create_run_for_flow, load_environment_settings, load_flow, normalized_system_id,
    require_system_action, required_flow_system_id, save_validation, validation_status,
    CreateRunOptions, EnvironmentRef, Flow, Json, Run, RunTrigger, StartValidationRunsRequest,
    StartValidationRunsResponse, StoredRun, Validation, ValidationStatus,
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
    let environment_key = validate_environment_key(&state, &request.environment_key)?;
    let flow_ids = normalize_ids(request.flow_ids, "run trigger requires at least one flow")?;
    let flows = load_requested_flows(&state, &flow_ids)?;
    let environment_system_id = environment_system_id(&state, &environment_key)?;
    for flow in &flows {
        let system_id = required_flow_system_id(flow)?;
        if system_id != environment_system_id {
            return Err(super::ApiError::BadRequest(format!(
                "flow '{}' does not belong to selected system environment '{environment_key}'",
                flow.id
            )));
        }
        require_system_action(&state, &headers, system_id, SystemAction::TriggerRun).await?;
    }

    let runs = start_runs(&state, &flows, &environment_key).await?;
    let mut validation =
        validation_for_request(request.change_context, environment_key, &flows, &runs);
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
    key: &str,
) -> Result<(), super::ApiError> {
    let environment = settings.environments.get(key).ok_or_else(|| {
        super::ApiError::BadRequest(format!("system environment '{key}' is not configured"))
    })?;
    if environment.prompt.trim().is_empty() {
        return Err(super::ApiError::BadRequest(format!(
            "system environment '{key}' is missing prompt"
        )));
    }
    Ok(())
}

fn validate_environment_key(state: &super::AppState, key: &str) -> Result<String, super::ApiError> {
    let environment_key = key.trim().to_string();
    if environment_key.is_empty() {
        return Err(super::ApiError::BadRequest(
            "run trigger requires a system environment".to_string(),
        ));
    }
    let settings = state.with_db(load_environment_settings)?;
    validate_selected_environment(&settings, &environment_key)?;
    Ok(environment_key)
}

fn environment_system_id(
    state: &super::AppState,
    environment_key: &str,
) -> Result<String, super::ApiError> {
    let settings = state.with_db(load_environment_settings)?;
    let environment = settings
        .environments
        .get(environment_key)
        .ok_or_else(|| super::ApiError::BadRequest("system environment not found".to_string()))?;
    normalized_system_id(environment.system_id.as_deref().unwrap_or(environment_key))
}

fn load_requested_flows(
    state: &super::AppState,
    flow_ids: &[String],
) -> Result<Vec<Flow>, super::ApiError> {
    state.with_db(|db| {
        let mut flows = Vec::new();
        for flow_id in flow_ids {
            let flow = load_flow(db, flow_id)?.ok_or_else(|| {
                super::ApiError::BadRequest(format!("flow '{flow_id}' is not configured"))
            })?;
            flows.push(flow);
        }
        Ok(flows)
    })
}

async fn start_runs(
    state: &super::AppState,
    flows: &[Flow],
    environment_key: &str,
) -> Result<Vec<Run>, super::ApiError> {
    let mut runs = Vec::new();
    for flow in flows {
        let environment = EnvironmentRef::parse(required_flow_system_id(flow)?, environment_key)
            .map_err(super::ApiError::BadRequest)?;
        let stored = create_run_for_flow(state, flow, create_options(environment)).await?;
        runs.push(stored.run);
    }
    Ok(runs)
}

fn create_options(environment: EnvironmentRef) -> CreateRunOptions {
    CreateRunOptions {
        trigger: RunTrigger::Manual,
        schedule_id: None,
        scheduled_for: None,
        environment: Some(environment),
    }
}

fn validation_for_request(
    change_context: serde_json::Value,
    environment_key: String,
    flows: &[Flow],
    runs: &[Run],
) -> Validation {
    let now = super::now_iso();
    Validation {
        id: super::Uuid::new_v4().to_string(),
        change_context,
        environment_key,
        flow_ids: flows.iter().map(|flow| flow.id.clone()).collect(),
        run_ids: runs.iter().map(|run| run.id.clone()).collect(),
        status: ValidationStatus::Running,
        synthesis: None,
        created_at: now.clone(),
        updated_at: now,
    }
}

fn normalize_ids(ids: Vec<String>, error: &str) -> Result<Vec<String>, super::ApiError> {
    let ids = ids
        .into_iter()
        .map(|id| id.trim().to_string())
        .filter(|id| !id.is_empty())
        .collect::<Vec<_>>();
    if ids.is_empty() {
        return Err(super::ApiError::BadRequest(error.to_string()));
    }
    Ok(ids)
}

fn stored_runs_from_runs(runs: &[Run]) -> Vec<StoredRun> {
    runs.iter()
        .cloned()
        .map(|run| StoredRun {
            run,
            manager_current: None,
            manager_last_result: None,
            manager_langsmith: None,
            trace_id: None,
            traceparent: None,
            harness_job_id: None,
            child_results: None,
        })
        .collect()
}

#[cfg(test)]
#[path = "validations.start_tests.rs"]
mod tests;

/// Starts grouped manual runs through the legacy run alias.
#[expect(
    dead_code,
    reason = "legacy alias is documented for OpenAPI generation, not invoked directly"
)]
#[utoipa::path(
    post,
    path = "/api/v1/runs/start",
    request_body = StartValidationRunsRequest,
    responses((status = 200, description = "Started grouped runs", body = StartValidationRunsResponse))
)]
pub(crate) async fn start_runs_alias() {}
