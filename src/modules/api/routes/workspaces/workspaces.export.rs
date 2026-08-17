use std::{collections::BTreeMap, sync::Arc};

use axum::{
    extract::{Path, State},
    http::HeaderMap,
    Json,
};
use serde::Serialize;

use crate::modules::api::service::systems_route::System;
use crate::modules::api::service::{
    load_environment_settings, load_flows, require_workspace_membership,
    systems_repository::load_systems_for_workspace, ApiError, AppState, Flow, SystemEnvironment,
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
