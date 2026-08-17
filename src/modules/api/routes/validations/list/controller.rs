use super::{ApiError, AppState, Arc, Json, State, Validation};
use crate::modules::api::service::validations_list_service::list_validations as list_validations_service;

/// Lists validations with current run-state projections.
#[utoipa::path(
    get,
    path = "/api/v1/validations",
    responses((status = 200, description = "Validations", body = [Validation]))
)]
pub(crate) async fn list_validations(
    State(state): State<Arc<AppState>>,
) -> Result<Json<Vec<Validation>>, ApiError> {
    Ok(Json(list_validations_service(&state)?))
}

#[cfg(test)]
#[path = "controller_tests.rs"]
mod tests;

/// Lists validations through the legacy release-check alias.
#[expect(
    dead_code,
    reason = "legacy alias is documented for OpenAPI generation, not invoked directly"
)]
#[utoipa::path(
    get,
    path = "/api/v1/release-checks",
    responses((status = 200, description = "Release checks", body = [Validation]))
)]
pub(crate) async fn list_release_checks_alias() {}
