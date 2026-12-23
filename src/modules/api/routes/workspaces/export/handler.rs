use std::{collections::BTreeMap, sync::Arc};

use axum::{
    extract::{Path, State},
    http::HeaderMap,
    Json,
};
use sea_query::{Alias, Expr, ExprTrait, Query};
use serde::Serialize;

use crate::modules::api::{
    query::query_map,
    service::{
        viewable_system_ids, load_environment_settings, load_flows, require_workspace_membership,
        systems_repository::{load_systems_for_workspace, system_ids_keeping_approvals},
        ApiError, AppState,
    },
};

use super::{
    contracts::WorkspaceExportEnvironment, projection::export_systems, WorkspaceExport,
    WORKSPACE_TRANSFER_VERSION,
};

/// Workspace export document plus the shared default Environments of the Registry.
#[derive(Debug, Serialize, utoipa::ToSchema)]
pub(crate) struct WorkspaceExportDocument {
    /// Flattened `version` and `systems` of the workspace transfer document.
    #[serde(flatten)]
    workspace: WorkspaceExport,
    /// Shared Environments by key. Omitted when none exist.
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    shared_environments: BTreeMap<String, WorkspaceExportEnvironment>,
}

/// Exports Registry-owned data for one Workspace after Auth Service authorizes access.
#[utoipa::path(
    get,
    path = "/api/v1/workspaces/{workspace_id}/export",
    params(("workspace_id" = String, Path, description = "Workspace identifier")),
    responses((status = 200, description = "Registry-owned workspace data", body = WorkspaceExportDocument))
)]
pub(crate) async fn export_workspace(
    State(state): State<Arc<AppState>>,
    Path(workspace_id): Path<String>,
    headers: HeaderMap,
) -> Result<Json<WorkspaceExportDocument>, ApiError> {
    require_workspace_membership(&state, &headers, &workspace_id).await?;
    let mut visible_systems = load_systems_for_workspace(&state, &workspace_id)?;
    let system_ids = visible_systems.iter().map(|system| system.id.as_str());
    let viewable = viewable_system_ids(&state, &headers, system_ids).await?;
    visible_systems.retain(|system| viewable.contains(&system.id));
    let (flows, environments, shared_rows) = state.with_db(|db| {
        Ok((
            load_flows(db)?,
            load_environment_settings(db, &workspace_id)?.environments,
            query_map(
                db,
                Query::select()
                    .columns([Alias::new("environment_key"), Alias::new("initial_prompt")])
                    .from(Alias::new("shared_environments"))
                    .and_where(Expr::col(Alias::new("workspace_id")).eq(workspace_id.as_str()))
                    .to_owned(),
                |row| Ok((row.try_get::<_, String>(0)?, row.try_get::<_, String>(1)?)),
            )?,
        ))
    })?;
    let shared_environments = shared_rows
        .into_iter()
        .map(|(key, prompt)| (key, WorkspaceExportEnvironment { prompt }))
        .collect();
    let kept = system_ids_keeping_approvals(&state)?;
    Ok(Json(WorkspaceExportDocument {
        workspace: WorkspaceExport {
            version: WORKSPACE_TRANSFER_VERSION,
            systems: export_systems(visible_systems, &flows, &environments, &kept),
        },
        shared_environments,
    }))
}
