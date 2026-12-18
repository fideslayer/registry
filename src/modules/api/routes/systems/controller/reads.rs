use std::sync::Arc;

use axum::{
    extract::{Path, Query, State},
    http::HeaderMap,
    Json,
};

use super::super::systems_contracts::{ListSystemsQuery, System};
use super::super::systems_service::{get_system as get_system_service, list_visible_systems};
use crate::modules::api::service::{ApiError, AppState};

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
