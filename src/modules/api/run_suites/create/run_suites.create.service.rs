use super::{
    normalized_system_id, ApiError, AppState, CreateRunSuiteRequest, RunSuite, RunSuiteStatus,
};
use crate::modules::api::service::run_suites_shared::{normalize_ids, normalize_optional_ids};

/// Validates and persists a new Run Suite.
pub(crate) fn create_run_suite(
    state: &AppState,
    request: CreateRunSuiteRequest,
) -> Result<RunSuite, ApiError> {
    let check = run_suite_for_create_request(request)?;
    state.with_db(|db| super::save_run_suite(db, &check))?;
    Ok(check)
}

/// Builds a normalized pending Run Suite from a create request.
pub(crate) fn run_suite_for_create_request(
    request: CreateRunSuiteRequest,
) -> Result<RunSuite, ApiError> {
    let environment = request.environment;
    normalized_system_id(environment.scoped_system_id().unwrap_or_default())?;
    let flow_ids = normalize_ids(request.flow_ids, "run_suite requires at least one flow")?;
    let run_ids = normalize_optional_ids(request.run_ids);
    let now = super::now_iso();
    Ok(RunSuite {
        id: super::Uuid::new_v4().to_string(),
        change_context: request.change_context,
        environment,
        flow_ids,
        run_ids,
        status: RunSuiteStatus::Pending,
        synthesis: None,
        created_at: now.clone(),
        updated_at: now,
    })
}

#[cfg(test)]
#[path = "run_suites.create.service.tests.rs"]
mod tests;
