use super::{ApiError, AppState, Arc, Json, State, RunSuite};
use crate::modules::api::service::run_suites_list_service::list_run_suites as list_run_suites_service;

/// Lists Run Suites with current run-state projections.
#[utoipa::path(
    get,
    path = "/api/v1/run-suites",
    responses((status = 200, description = "RunSuites", body = [RunSuite]))
)]
pub(crate) async fn list_run_suites(
    State(state): State<Arc<AppState>>,
) -> Result<Json<Vec<RunSuite>>, ApiError> {
    Ok(Json(list_run_suites_service(&state)?))
}


#[cfg(test)]
#[path = "controller_tests.rs"]
mod tests;
