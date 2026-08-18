use std::{collections::HashSet, sync::Arc};

use super::export::{WorkspaceExportSystem, WorkspaceImport, WorkspaceImportResult};
use crate::modules::api::service::systems_route::System;
use crate::modules::api::service::{
    load_environment_settings, now_iso, require_workspace_membership, save_environment_settings,
    save_flow,
    systems_create::required_system_name,
    systems_repository::{load_system_by_workspace_and_name, load_systems, save_system},
    ApiError, AppState, DeploymentEnvironment, EnvironmentRef, EnvironmentSettings, Flow,
};
use axum::{
    extract::{Path, State},
    http::HeaderMap,
    Json,
};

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
    let persisted_system_ids = load_systems(&state)?
        .into_iter()
        .map(|system| system.id)
        .collect::<HashSet<_>>();

    let imported_systems = prepared
        .iter()
        .map(|(_, system, _)| system)
        .cloned()
        .collect::<Vec<_>>();
    state.with_db(|db| {
        let mut environments = load_environment_settings(db)?
            .environments
            .into_iter()
            .filter(|environment| persisted_system_ids.contains(environment.reference.system_id()))
            .collect::<Vec<_>>();
        for (_, _, system_data) in &prepared {
            for flow in &system_data.flows {
                save_flow(db, flow)?;
            }
            for environment in &system_data.environments {
                if environments.iter().any(|existing| {
                    existing.reference == environment.reference
                        && existing.prompt != environment.prompt
                }) {
                    return Err(ApiError::BadRequest(format!(
                        "environment '{}:{}' already exists with different prompt",
                        environment.reference.system_id(),
                        environment.reference.key().as_str()
                    )));
                }
                if environments
                    .iter()
                    .all(|existing| existing.reference != environment.reference)
                {
                    environments.push(environment.clone());
                }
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
    environments: Vec<DeploymentEnvironment>,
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
            .map(|environment| imported_environment(environment, &system))
            .collect::<Result<Vec<_>, _>>()?;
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
    environment: DeploymentEnvironment,
    system: &System,
) -> Result<DeploymentEnvironment, ApiError> {
    if environment.reference.key().as_str().trim().is_empty()
        || environment.prompt.trim().is_empty()
    {
        return Err(ApiError::BadRequest(
            "environment key and prompt are required".to_string(),
        ));
    }
    Ok(DeploymentEnvironment {
        reference: EnvironmentRef::parse(system.id.clone(), environment.reference.key().as_str())
            .map_err(ApiError::BadRequest)?,
        system_name: Some(system.name.clone()),
        prompt: environment.prompt.trim().to_string(),
    })
}
