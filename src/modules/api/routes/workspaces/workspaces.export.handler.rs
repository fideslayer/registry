use std::sync::Arc;

use axum::{
    extract::{Path, State},
    http::HeaderMap,
    Json,
};

use crate::modules::api::service::{
    can_view_system, load_environment_settings, load_flows, require_workspace_membership,
    systems_repository::load_systems_for_workspace, ApiError, AppState,
};

use super::{projection::export_system, WorkspaceExport, WORKSPACE_TRANSFER_VERSION};

/// Exports Registry-owned data for one Workspace after Auth Service authorizes access.
#[utoipa::path(
    get,
    path = "/api/v1/workspaces/{workspace_id}/export",
    params(("workspace_id" = String, Path, description = "Workspace identifier")),
    responses((status = 200, description = "Registry-owned workspace data", body = WorkspaceExport))
)]
pub(crate) async fn export_workspace(
    State(state): State<Arc<AppState>>,
    Path(workspace_id): Path<String>,
    headers: HeaderMap,
) -> Result<Json<WorkspaceExport>, ApiError> {
    require_workspace_membership(&state, &headers, &workspace_id).await?;
    let mut visible_systems = Vec::new();
    for system in load_systems_for_workspace(&state, &workspace_id)? {
        if can_view_system(&state, &headers, &system.id).await? {
            visible_systems.push(system);
        }
    }
    visible_systems.sort_by(|left, right| {
        left.name
            .to_lowercase()
            .cmp(&right.name.to_lowercase())
            .then_with(|| left.id.cmp(&right.id))
    });
    let (flows, environments) =
        state.with_db(|db| Ok((load_flows(db)?, load_environment_settings(db)?.environments)))?;
    Ok(Json(WorkspaceExport {
        version: WORKSPACE_TRANSFER_VERSION,
        systems: visible_systems
            .into_iter()
            .map(|system| export_system(system, &flows, &environments))
            .collect(),
    }))
}
