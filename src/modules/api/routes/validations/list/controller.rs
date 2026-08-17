use super::{ApiError, AppState, Arc, Json, State, Validation};
use crate::modules::api::service::validations_list_service::list_validations as list_validations_service;

/// Lists validations with current run-state projections.
#[utoipa::path(get, path = "/api/v1/validations")]
pub(crate) async fn list_validations(
    State(state): State<Arc<AppState>>,
) -> Result<Json<Vec<Validation>>, ApiError> {
    Ok(Json(list_validations_service(&state)?))
}

#[cfg(test)]
#[path = "controller_tests.rs"]
mod tests;
