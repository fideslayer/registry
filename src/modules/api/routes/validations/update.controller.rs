use axum::{
    extract::Path,
    http::{HeaderMap, StatusCode},
};

use super::{ApiError, AppState, Arc, Json, State, UpdateValidationRequest, Validation};
use crate::modules::api::service::validations_update_service::{
    delete_validation as delete_validation_service, get_validation as get_validation_service,
    update_validation as update_validation_service,
};

/// Reads one validation after authorization for every owning System.
pub(crate) async fn get_validation(
    State(state): State<Arc<AppState>>,
    Path(validation_id): Path<String>,
    headers: HeaderMap,
) -> Result<Json<Validation>, ApiError> {
    Ok(Json(
        get_validation_service(&state, &headers, &validation_id).await?,
    ))
}

/// Replaces validation configuration when attached Run history remains semantically stable.
pub(crate) async fn update_validation(
    State(state): State<Arc<AppState>>,
    Path(validation_id): Path<String>,
    headers: HeaderMap,
    Json(request): Json<UpdateValidationRequest>,
) -> Result<Json<Validation>, ApiError> {
    Ok(Json(
        update_validation_service(&state, &headers, &validation_id, request).await?,
    ))
}

/// Deletes one validation without mutating attached Runs.
pub(crate) async fn delete_validation(
    State(state): State<Arc<AppState>>,
    Path(validation_id): Path<String>,
    headers: HeaderMap,
) -> Result<StatusCode, ApiError> {
    if !delete_validation_service(&state, &headers, &validation_id).await? {
        return Err(ApiError::NotFound);
    }
    Ok(StatusCode::NO_CONTENT)
}
