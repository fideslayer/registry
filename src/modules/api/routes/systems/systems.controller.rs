use std::sync::Arc;

use axum::{
    extract::{Path, Query, State},
    http::{HeaderMap, StatusCode},
    Json,
};
use serde::{Deserialize, Serialize};

use super::systems_service::{
    delete_system_by_id, grant_creator_owner, load_system, load_systems, required_system_name,
    required_workspace_id, save_system, system_id, update_system_name,
};
use crate::modules::api::service::{
    can_view_system, flows_route_service::access_policy::SystemAction, require_system_action,
    require_workspace_membership, ApiError, AppState,
};

#[derive(Debug, Deserialize)]
pub(crate) struct CreateSystemRequest {
    pub(crate) name: String,
    pub(crate) workspace_id: String,
}

#[derive(Debug, Deserialize)]
pub(crate) struct UpdateSystemRequest {
    pub(crate) name: String,
}

#[derive(Debug, Serialize)]
pub(crate) struct System {
    pub(crate) id: String,
    pub(crate) name: String,
    pub(crate) workspace_id: String,
}

#[derive(Debug, Deserialize)]
pub(crate) struct ListSystemsQuery {
    pub(crate) workspace_id: Option<String>,
}

/// Lists only persisted Systems that the authenticated principal may view.
pub(crate) async fn list_systems(
    State(state): State<Arc<AppState>>,
    Query(query): Query<ListSystemsQuery>,
    headers: HeaderMap,
) -> Result<Json<Vec<System>>, ApiError> {
    let systems = load_systems(&state)?;
    let mut visible = Vec::new();
    for system in systems {
        if query
            .workspace_id
            .as_deref()
            .is_some_and(|workspace_id| workspace_id != system.workspace_id)
        {
            continue;
        }
        if can_view_system(&state, &headers, &system.id).await? {
            visible.push(system);
        }
    }
    Ok(Json(visible))
}

/// Reads one persisted System only after Auth Service authorizes its workspace.
pub(crate) async fn get_system(
    State(state): State<Arc<AppState>>,
    Path(system_id): Path<String>,
    headers: HeaderMap,
) -> Result<Json<System>, ApiError> {
    require_system_action(&state, &headers, &system_id, SystemAction::ViewSystem).await?;
    load_system(&state, &system_id)?
        .map(Json)
        .ok_or(ApiError::NotFound)
}

/// Persists Registry-owned System data after Auth Service authorizes its workspace.
pub(crate) async fn create_system(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Json(request): Json<CreateSystemRequest>,
) -> Result<Json<System>, ApiError> {
    let name = request.name.trim();
    let workspace_id = required_workspace_id(&request.workspace_id)?;
    let system = System {
        id: system_id(name)?,
        name: name.to_string(),
        workspace_id,
    };

    require_workspace_membership(&state, &headers, &system.workspace_id).await?;
    grant_creator_owner(&state, &headers, &system).await?;
    save_system(&state, &system)?;
    Ok(Json(system))
}

/// Updates one Registry-owned System after Auth Service authorizes its persisted workspace.
pub(crate) async fn update_system(
    State(state): State<Arc<AppState>>,
    Path(system_id): Path<String>,
    headers: HeaderMap,
    Json(request): Json<UpdateSystemRequest>,
) -> Result<Json<System>, ApiError> {
    require_system_action(&state, &headers, &system_id, SystemAction::EditSystem).await?;
    let name = required_system_name(&request.name)?;
    update_system_name(&state, &system_id, &name)?
        .map(Json)
        .ok_or(ApiError::NotFound)
}

/// Deletes one Registry-owned System after Auth Service authorizes its persisted workspace.
pub(crate) async fn delete_system(
    State(state): State<Arc<AppState>>,
    Path(system_id): Path<String>,
    headers: HeaderMap,
) -> Result<StatusCode, ApiError> {
    require_system_action(&state, &headers, &system_id, SystemAction::DeleteSystem).await?;
    if !delete_system_by_id(&state, &system_id)? {
        return Err(ApiError::NotFound);
    }
    Ok(StatusCode::NO_CONTENT)
}
