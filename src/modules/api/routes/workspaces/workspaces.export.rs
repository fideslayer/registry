use std::{collections::BTreeMap, sync::Arc};

use axum::{
    extract::{Path, State},
    http::HeaderMap,
    Json,
};
use serde::{Deserialize, Serialize};

use crate::modules::api::service::systems_route::System;
use crate::modules::api::service::{
    load_environment_settings, load_flows, now_iso, require_workspace_membership,
    save_environment_settings, save_flow,
    systems_create::required_system_name,
    systems_repository::{
        load_system_by_workspace_and_name, load_systems_for_workspace, save_system,
    },
    ApiError, AppState, EnvironmentSettings, Flow, SystemEnvironment,
};

/// Portable Registry-owned data exported from a Workspace.
#[derive(Debug, Serialize, utoipa::ToSchema)]
pub(crate) struct WorkspaceExport {
    version: u8,
    workspace_id: String,
    systems: Vec<WorkspaceExportSystem>,
}

/// One System and its Registry-owned children in a workspace transfer document.
#[derive(Debug, Serialize, Deserialize, utoipa::ToSchema)]
pub(crate) struct WorkspaceExportSystem {
    pub(crate) id: String,
    pub(crate) name: String,
    pub(crate) flows: Vec<Flow>,
    pub(crate) environments: BTreeMap<String, SystemEnvironment>,
}

/// Typed request body accepted by the Registry-owned workspace import endpoint.
#[derive(Debug, Deserialize, utoipa::ToSchema)]
pub(crate) struct WorkspaceImport {
    pub(crate) version: u8,
    pub(crate) workspace_id: String,
    pub(crate) systems: Vec<WorkspaceExportSystem>,
}

/// Server-owned resources created or reused by a workspace import.
#[derive(Debug, Serialize, utoipa::ToSchema)]
pub(crate) struct WorkspaceImportResult {
    pub(crate) workspace_id: String,
    pub(crate) systems: Vec<System>,
}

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

/// Imports Registry-owned data into one authorized Workspace using fresh server-owned identifiers.
#[utoipa::path(
    post,
    path = "/api/v1/workspaces/{workspace_id}/import",
    params(("workspace_id" = String, Path, description = "Destination workspace identifier")),
    request_body = WorkspaceImport,
    responses((status = 200, description = "Imported Registry-owned workspace data", body = WorkspaceImportResult))
)]
pub(crate) async fn import_workspace(
    State(state): State<Arc<AppState>>,
    Path(workspace_id): Path<String>,
    headers: HeaderMap,
    Json(request): Json<WorkspaceImport>,
) -> Result<Json<WorkspaceImportResult>, ApiError> {
    require_workspace_membership(&state, &headers, &workspace_id).await?;
    if request.version != 2 {
        return Err(ApiError::BadRequest(
            "workspace import version must be 2".to_string(),
        ));
    }
    let _source_workspace_id = request.workspace_id.trim();
    let prepared = prepare_import(&state, &workspace_id, request.systems)?;
    for (_, system, _) in &prepared {
        if load_system_by_workspace_and_name(&state, &workspace_id, &system.name)?.is_none() {
            save_system(&state, system)?;
        }
    }

    let imported_systems = prepared
        .iter()
        .map(|(_, system, _)| system)
        .cloned()
        .collect::<Vec<_>>();
    state.with_db(|db| {
        let mut environments = load_environment_settings(db)?.environments;
        for (_, _, system_data) in &prepared {
            for flow in &system_data.flows {
                save_flow(db, flow)?;
            }
            for (key, environment) in &system_data.environments {
                if let Some(existing) = environments.get(key) {
                    if existing.system_id != environment.system_id {
                        return Err(ApiError::BadRequest(format!(
                            "environment '{key}' already belongs to another System"
                        )));
                    }
                }
                environments.insert(key.clone(), environment.clone());
            }
        }
        save_environment_settings(db, &EnvironmentSettings { environments })
    })?;

    Ok(Json(WorkspaceImportResult {
        workspace_id,
        systems: imported_systems,
    }))
}

struct PreparedImportSystem {
    flows: Vec<Flow>,
    environments: BTreeMap<String, SystemEnvironment>,
}

fn prepare_import(
    state: &AppState,
    workspace_id: &str,
    systems: Vec<WorkspaceExportSystem>,
) -> Result<Vec<(String, System, PreparedImportSystem)>, ApiError> {
    let mut prepared = Vec::with_capacity(systems.len());
    for imported in systems {
        let name = required_system_name(&imported.name)?;
        let system =
            load_system_by_workspace_and_name(state, workspace_id, &name)?.unwrap_or(System {
                id: uuid::Uuid::new_v4().to_string(),
                name,
                workspace_id: workspace_id.to_string(),
            });
        let flows = imported
            .flows
            .into_iter()
            .map(|flow| imported_flow(flow, &system.id))
            .collect::<Result<Vec<_>, _>>()?;
        let environments = imported
            .environments
            .into_iter()
            .map(|(key, environment)| imported_environment(key, environment, &system))
            .collect::<Result<BTreeMap<_, _>, _>>()?;
        prepared.push((
            imported.id,
            system,
            PreparedImportSystem {
                flows,
                environments,
            },
        ));
    }
    Ok(prepared)
}

fn imported_flow(flow: Flow, system_id: &str) -> Result<Flow, ApiError> {
    if flow.skill.trim().is_empty() {
        return Err(ApiError::BadRequest("flow skill is required".to_string()));
    }
    Ok(Flow {
        id: uuid::Uuid::new_v4().to_string(),
        system_id: Some(system_id.to_string()),
        name: flow.name.trim().to_string(),
        skill: flow.skill.trim().to_string(),
        created_at: now_iso(),
    })
}

fn imported_environment(
    key: String,
    environment: SystemEnvironment,
    system: &System,
) -> Result<(String, SystemEnvironment), ApiError> {
    let key = key.trim().to_string();
    if key.is_empty() || environment.prompt.trim().is_empty() {
        return Err(ApiError::BadRequest(
            "environment key and prompt are required".to_string(),
        ));
    }
    Ok((
        key,
        SystemEnvironment {
            system_id: Some(system.id.clone()),
            system_name: Some(system.name.clone()),
            prompt: environment.prompt.trim().to_string(),
        },
    ))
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
