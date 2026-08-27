use std::sync::Arc;

use axum::{
    extract::{Path, Query, State},
    http::{HeaderMap, StatusCode},
    Json,
};
use serde::{Deserialize, Serialize};

use super::systems_service::{
    create_system as create_system_service, delete_system as delete_system_service,
    get_system as get_system_service, list_visible_systems, update_system as update_system_service,
};
use crate::modules::api::service::{ApiError, AppState};

#[derive(Debug, Deserialize, utoipa::ToSchema)]
/// Defines the `CreateSystemRequest` internal type.
pub(crate) struct CreateSystemRequest {
    /// Holds the `name` value.
    pub(crate) name: String,
    /// Holds the `workspace_id` value.
    pub(crate) workspace_id: String,
}

#[derive(Debug, Deserialize, utoipa::ToSchema)]
/// Defines the `UpdateSystemRequest` internal type.
pub(crate) struct UpdateSystemRequest {
    /// Holds the `name` value.
    pub(crate) name: String,
}

#[derive(Clone, Debug, Serialize, utoipa::ToSchema)]
/// Defines the `System` internal type.
pub(crate) struct System {
    /// Holds the `id` value.
    pub(crate) id: String,
    /// Holds the `name` value.
    pub(crate) name: String,
    /// Holds the `workspace_id` value.
    pub(crate) workspace_id: String,
}

#[derive(Debug, Deserialize, utoipa::IntoParams)]
#[into_params(parameter_in = Query)]
/// Defines the `ListSystemsQuery` internal type.
pub(crate) struct ListSystemsQuery {
    /// Holds the `workspace_id` value.
    pub(crate) workspace_id: Option<String>,
}

/// Lists only persisted Systems that the authenticated principal may view.
#[utoipa::path(
    get,
    path = "/api/v1/systems",
    params(ListSystemsQuery),
    responses((status = 200, description = "Visible systems", body = [System]))
)]
pub(crate) async fn list_systems(
    State(state): State<Arc<AppState>>,
    Query(query): Query<ListSystemsQuery>,
    headers: HeaderMap,
) -> Result<Json<Vec<System>>, ApiError> {
    Ok(Json(
        list_visible_systems(&state, &headers, query.workspace_id.as_deref()).await?,
    ))
}

/// Reads one persisted System only after Auth Service authorizes its workspace.
#[utoipa::path(
    get,
    path = "/api/v1/systems/{system_id}",
    params(("system_id" = String, Path, description = "Persisted System identifier")),
    responses(
        (status = 200, description = "System", body = System),
        (status = 404, description = "System not found")
    )
)]
pub(crate) async fn get_system(
    State(state): State<Arc<AppState>>,
    Path(system_id): Path<String>,
    headers: HeaderMap,
) -> Result<Json<System>, ApiError> {
    Ok(Json(
        get_system_service(&state, &headers, &system_id).await?,
    ))
}
