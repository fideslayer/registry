use super::{ApiError, AppState, Arc, CreateValidationRequest, Json, State, Validation};
use crate::modules::api::service::validations_create_service::create_validation as create_validation_service;

/// Creates a pending validation.
#[utoipa::path(
    post,
    path = "/api/v1/validations",
    request_body = CreateValidationRequest,
    responses((status = 200, description = "Created validation", body = Validation))
)]
pub(crate) async fn create_validation(
    State(state): State<Arc<AppState>>,
    Json(request): Json<CreateValidationRequest>,
) -> Result<Json<Validation>, ApiError> {
    Ok(Json(create_validation_service(&state, request)?))
}

#[cfg(test)]
#[path = "controller_tests.rs"]
mod tests;

/// Creates a validation through the legacy release-check alias.
#[expect(
    dead_code,
    reason = "legacy alias is documented for OpenAPI generation, not invoked directly"
)]
#[utoipa::path(
    post,
    path = "/api/v1/release-checks",
    request_body = CreateValidationRequest,
    responses((status = 200, description = "Created release check", body = Validation))
)]
pub(crate) const fn create_release_check_alias() {}
