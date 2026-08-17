use std::{collections::BTreeMap, sync::Arc};

use axum::{
    extract::{Path, State},
    http::HeaderMap,
    Json,
};
use serde::Serialize;
use serde_json::Value;

use crate::modules::api::service::systems_route::System;
use crate::modules::api::service::{
    load_environment_settings, load_flows, require_workspace_membership,
    systems_repository::load_systems_for_workspace,
    workspaces_proxy::{membership_path, proxy_workspace_request, workspace_path},
    ApiError, AppState, Flow, SystemEnvironment,
};

#[derive(Debug, Serialize)]
pub(crate) struct WorkspaceExport {
    version: u8,
    workspace_id: String,
    systems: Vec<WorkspaceExportSystem>,
}

#[derive(Debug, Serialize)]
struct WorkspaceExportSystem {
    id: String,
    name: String,
    flows: Vec<Flow>,
    environments: BTreeMap<String, SystemEnvironment>,
}

/// Exports Registry-owned data for one Workspace after Auth Service authorizes access.
pub(crate) async fn export_workspace(
    State(state): State<Arc<AppState>>,
    Path(workspace_id): Path<String>,
    headers: HeaderMap,
) -> Result<Json<WorkspaceExport>, ApiError> {
    require_workspace_membership(&state, &headers, &workspace_id).await?;
    let systems = load_systems_for_workspace(&state, &workspace_id)?;
    let (flows, environments) =
        state.with_db(|db| Ok((load_flows(db)?, load_environment_settings(db)?.environments)))?;

    Ok(Json(WorkspaceExport {
        version: 2,
        workspace_id,
        systems: systems
            .into_iter()
            .map(|system| export_system(system, &flows, &environments))
            .collect(),
    }))
}

fn export_system(
    system: System,
    flows: &[Flow],
    environments: &BTreeMap<String, SystemEnvironment>,
) -> WorkspaceExportSystem {
    let id = system.id;
    WorkspaceExportSystem {
        name: system.name,
        flows: flows
            .iter()
            .filter(|flow| flow.system_id.as_deref() == Some(id.as_str()))
            .cloned()
            .collect(),
        environments: environments
            .iter()
            .filter(|(_, environment)| environment.system_id.as_deref() == Some(id.as_str()))
            .map(|(key, environment)| (key.clone(), environment.clone()))
            .collect(),
        id,
    }
}

/// Lists workspaces the authenticated caller may access through Auth Service.
#[utoipa::path(
    get,
    path = "/api/v1/workspaces",
    responses((status = 200, description = "Visible workspaces", body = [Object]))
)]
pub(crate) async fn list_workspaces(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
) -> Result<Json<Value>, ApiError> {
    proxy_workspace_request(
        &state,
        &headers,
        reqwest::Method::GET,
        "/v1/workspaces",
        None,
    )
    .await
}

/// Reads a single Workspace the authenticated caller may access through Auth Service.
#[utoipa::path(
    get,
    path = "/api/v1/workspaces/{workspace_id}",
    params(("workspace_id" = String, Path, description = "Workspace identifier")),
    responses((status = 200, description = "Workspace", body = Object))
)]
pub(crate) async fn get_workspace(
    State(state): State<Arc<AppState>>,
    Path(workspace_id): Path<String>,
    headers: HeaderMap,
) -> Result<Json<Value>, ApiError> {
    proxy_workspace_request(
        &state,
        &headers,
        reqwest::Method::GET,
        &workspace_path(&workspace_id),
        None,
    )
    .await
}

/// Lists persisted memberships for a Workspace after Auth Service confirms owner access.
#[utoipa::path(
    get,
    path = "/api/v1/workspaces/{workspace_id}/memberships",
    params(("workspace_id" = String, Path, description = "Workspace identifier")),
    responses((status = 200, description = "Workspace memberships", body = [Object]))
)]
pub(crate) async fn list_workspace_memberships(
    State(state): State<Arc<AppState>>,
    Path(workspace_id): Path<String>,
    headers: HeaderMap,
) -> Result<Json<Value>, ApiError> {
    proxy_workspace_request(
        &state,
        &headers,
        reqwest::Method::GET,
        &membership_path(&workspace_id, None),
        None,
    )
    .await
}

/// Adds a persisted Workspace membership through the private Auth Service boundary.
#[utoipa::path(
    post,
    path = "/api/v1/workspaces/{workspace_id}/memberships",
    params(("workspace_id" = String, Path, description = "Workspace identifier")),
    request_body = Object,
    responses((status = 200, description = "Created workspace membership", body = Object))
)]
pub(crate) async fn create_workspace_membership(
    State(state): State<Arc<AppState>>,
    Path(workspace_id): Path<String>,
    headers: HeaderMap,
    Json(request): Json<Value>,
) -> Result<Json<Value>, ApiError> {
    proxy_workspace_request(
        &state,
        &headers,
        reqwest::Method::POST,
        &membership_path(&workspace_id, None),
        Some(request),
    )
    .await
}

/// Changes a persisted Workspace membership role through Auth Service.
#[utoipa::path(
    patch,
    path = "/api/v1/workspaces/{workspace_id}/memberships/{user_id}",
    params(
        ("workspace_id" = String, Path, description = "Workspace identifier"),
        ("user_id" = String, Path, description = "Stable user identifier")
    ),
    request_body = Object,
    responses((status = 200, description = "Updated workspace membership", body = Object))
)]
pub(crate) async fn update_workspace_membership(
    State(state): State<Arc<AppState>>,
    Path((workspace_id, user_id)): Path<(String, String)>,
    headers: HeaderMap,
    Json(request): Json<Value>,
) -> Result<Json<Value>, ApiError> {
    proxy_workspace_request(
        &state,
        &headers,
        reqwest::Method::PATCH,
        &membership_path(&workspace_id, Some(&user_id)),
        Some(request),
    )
    .await
}

/// Removes a persisted Workspace membership through Auth Service.
#[utoipa::path(
    delete,
    path = "/api/v1/workspaces/{workspace_id}/memberships/{user_id}",
    params(
        ("workspace_id" = String, Path, description = "Workspace identifier"),
        ("user_id" = String, Path, description = "Stable user identifier")
    ),
    responses((status = 200, description = "Deleted workspace membership", body = Object))
)]
pub(crate) async fn delete_workspace_membership(
    State(state): State<Arc<AppState>>,
    Path((workspace_id, user_id)): Path<(String, String)>,
    headers: HeaderMap,
) -> Result<Json<Value>, ApiError> {
    proxy_workspace_request(
        &state,
        &headers,
        reqwest::Method::DELETE,
        &membership_path(&workspace_id, Some(&user_id)),
        None,
    )
    .await
}
