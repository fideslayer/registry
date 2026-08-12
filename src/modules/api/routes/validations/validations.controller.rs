use super::{Json, Validation};

/// List validations operation for the product API server.
pub(crate) async fn list_validations(
    super::State(state): super::State<super::Arc<super::AppState>>,
) -> Result<Json<Vec<Validation>>, super::ApiError> {
    Ok(Json(super::validations_service::list_validations(&state)?))
}

/// Create validation operation for the product API server.
pub(crate) async fn create_validation(
    super::State(state): super::State<super::Arc<super::AppState>>,
    Json(request): Json<super::CreateValidationRequest>,
) -> Result<Json<Validation>, super::ApiError> {
    Ok(Json(super::validations_service::create_validation(
        &state, request,
    )?))
}
