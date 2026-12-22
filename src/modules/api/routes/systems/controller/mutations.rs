use std::sync::Arc;

use axum::{
    extract::{Path, State},
    http::{HeaderMap, StatusCode},
    Json,
};

use super::super::systems_contracts::{CreateSystemRequest, System, UpdateSystemRequest};
use super::super::systems_service::{
    create_system as create_system_service, delete_system as delete_system_service,
    update_system as update_system_service,
};
use crate::modules::api::service::{ApiError, AppState};

/// Persists Registry-owned System data after Auth Service authorizes its workspace.
#[utoipa::path(
    post,
    path = "/api/v1/systems",
    request_body = CreateSystemRequest,
    responses((status = 200, description = "Created system", body = System))
)]
pub(crate) async fn create_system(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Json(request): Json<CreateSystemRequest>,
) -> Result<Json<System>, ApiError> {
    Ok(Json(
        create_system_service(&state, &headers, request).await?,
    ))
}

/// Updates one Registry-owned System after Auth Service authorizes its persisted workspace.
#[utoipa::path(
    put,
    path = "/api/v1/systems/{system_id}",
    params(("system_id" = String, Path, description = "Persisted System identifier")),
    request_body = UpdateSystemRequest,
    responses(
        (status = 200, description = "Updated system", body = System),
        (status = 404, description = "System not found")
    )
)]
pub(crate) async fn update_system(
    State(state): State<Arc<AppState>>,
    Path(system_id): Path<String>,
    headers: HeaderMap,
    Json(request): Json<UpdateSystemRequest>,
) -> Result<Json<System>, ApiError> {
    Ok(Json(
        update_system_service(&state, &headers, &system_id, request).await?,
    ))
}

/// Deletes one Registry-owned System after Auth Service authorizes its persisted workspace.
#[utoipa::path(
    delete,
    path = "/api/v1/systems/{system_id}",
    params(("system_id" = String, Path, description = "Persisted System identifier")),
    responses(
        (status = 204, description = "System deleted"),
        (status = 404, description = "System not found")
    )
)]
pub(crate) async fn delete_system(
    State(state): State<Arc<AppState>>,
    Path(system_id): Path<String>,
    headers: HeaderMap,
) -> Result<StatusCode, ApiError> {
    if !delete_system_service(&state, &headers, &system_id).await? {
        return Err(ApiError::NO_SYSTEM);
    }
    Ok(StatusCode::NO_CONTENT)
}
