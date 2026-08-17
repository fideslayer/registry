use super::{ApiError, AppState, Arc, CreateValidationRequest, Json, State, Validation};
use crate::modules::api::service::validations_create_service::create_validation as create_validation_service;

/// Creates a pending validation.
#[utoipa::path(post, path = "/api/v1/validations")]
pub(crate) async fn create_validation(
    State(state): State<Arc<AppState>>,
    Json(request): Json<CreateValidationRequest>,
) -> Result<Json<Validation>, ApiError> {
    Ok(Json(create_validation_service(&state, request)?))
}

#[cfg(test)]
#[path = "controller_tests.rs"]
mod tests;
