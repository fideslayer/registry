use axum::extract::Query;
use serde::Deserialize;

use super::{ApiError, AppState, Arc, Json, State, RunSuite};
use crate::modules::api::service::run_suites_list_service::list_run_suites as list_run_suites_service;

/// Optional filters accepted by the Run Suite listing operation.
#[derive(Debug, Deserialize, utoipa::IntoParams)]
#[into_params(parameter_in = Query)]
pub(crate) struct ListRunSuitesQuery {
    /// Restricts results to Run Suites that include this Run id.
    pub(crate) run_id: Option<String>,
}

/// Lists Run Suites with current run-state projections.
#[utoipa::path(
    get,
    path = "/api/v1/run-suites",
    params(ListRunSuitesQuery),
    responses((status = 200, description = "RunSuites", body = [RunSuite]))
)]
pub(crate) async fn list_run_suites(
    State(state): State<Arc<AppState>>,
    Query(query): Query<ListRunSuitesQuery>,
) -> Result<Json<Vec<RunSuite>>, ApiError> {
    Ok(Json(list_run_suites_service(&state, query.run_id.as_deref())?))
}


#[cfg(test)]
#[path = "run_suites.list.controller.tests.rs"]
mod tests;
