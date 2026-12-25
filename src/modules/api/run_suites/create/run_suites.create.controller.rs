use super::{ApiError, AppState, Arc, CreateRunSuiteRequest, Json, State, RunSuite};
use crate::modules::api::service::run_suites_create_service::create_run_suite as create_run_suite_service;

/// Creates a pending Run Suite.
#[utoipa::path(
    post,
    path = "/api/v1/run-suites",
    request_body = CreateRunSuiteRequest,
    responses((status = 200, description = "Created run_suite", body = RunSuite))
)]
pub(crate) async fn create_run_suite(
    State(state): State<Arc<AppState>>,
    Json(request): Json<CreateRunSuiteRequest>,
) -> Result<Json<RunSuite>, ApiError> {
    Ok(Json(create_run_suite_service(&state, request)?))
}


#[cfg(test)]
#[path = "run_suites.create.controller.tests.rs"]
mod tests;
