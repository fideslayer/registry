use std::{collections::HashSet, sync::Arc};

use super::export::{
    WorkspaceExportEnvironment, WorkspaceExportFlow, WorkspaceExportSystem, WorkspaceImport,
    WorkspaceImportResult,
};
use crate::modules::api::service::flows_route_service::flowchart::validate_mermaid_flowchart;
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
    Ok(Json(apply_workspace_import(
        &state,
        &workspace_id,
        request,
    )?))
}

/// Validates and applies one Registry-owned workspace import.
pub(super) fn apply_workspace_import(
    state: &AppState,
    workspace_id: &str,
    request: WorkspaceImport,
) -> Result<WorkspaceImportResult, ApiError> {
    validate_import_version(request.version)?;
    let prepared = prepare_import(state, workspace_id, request.systems)?;
    for (system, _) in &prepared {
        if load_system_by_workspace_and_name(state, workspace_id, &system.name)?.is_none() {
            save_system(state, system)?;
        }
    }
    let persisted_system_ids = load_systems(state)?
        .into_iter()
        .map(|system| system.id)
        .collect::<HashSet<_>>();

    let imported_systems = prepared
        .iter()
        .map(|(system, _)| system)
        .cloned()
        .collect::<Vec<_>>();
    state.with_db(|db| {
        let mut environments = load_environment_settings(db)?
            .environments
            .into_iter()
            .filter(|environment| persisted_system_ids.contains(environment.reference.system_id()))
            .collect::<Vec<_>>();
        for (_, system_data) in &prepared {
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

    Ok(WorkspaceImportResult {
        workspace_id: workspace_id.to_string(),
        systems: imported_systems,
    })
}

/// Validated resources prepared for one imported System without persistence.
pub(super) struct PreparedImportSystem {
    /// Fresh Flow records that applying the import would create.
    pub(super) flows: Vec<Flow>,
    /// Environment records that applying the import would create or reuse.
    pub(super) environments: Vec<DeploymentEnvironment>,
}

/// Rejects import documents that do not use the current portable format.
pub(super) fn validate_import_version(version: u8) -> Result<(), ApiError> {
    if version != 2 {
        return Err(ApiError::BadRequest(
            "workspace import version must be 2".to_string(),
        ));
    }
    Ok(())
}

/// Validates and materializes import records without persisting them.
pub(super) fn prepare_import(
    state: &AppState,
    workspace_id: &str,
    systems: Vec<WorkspaceExportSystem>,
) -> Result<Vec<(System, PreparedImportSystem)>, ApiError> {
    let mut prepared = Vec::with_capacity(systems.len());
    for imported in systems {
        let name = required_system_name(&imported.name)?;
        let system =
            load_system_by_workspace_and_name(state, workspace_id, &name)?.unwrap_or_else(|| {
                System {
                    id: uuid::Uuid::new_v4().to_string(),
                    name,
                    workspace_id: workspace_id.to_string(),
                }
            });
        let flows = imported
            .flows
            .iter()
            .map(|flow| imported_flow(flow, &system.id))
            .collect::<Result<Vec<_>, _>>()?;
        let environments = imported
            .environments
            .iter()
            .map(|(key, environment)| imported_environment(key, environment, &system))
            .collect::<Result<Vec<_>, _>>()?;
        prepared.push((
            system,
            PreparedImportSystem {
                flows,
                environments,
            },
        ));
    }
    Ok(prepared)
}

/// Performs the `imported_flow` internal operation.
fn imported_flow(flow: &WorkspaceExportFlow, system_id: &str) -> Result<Flow, ApiError> {
    if flow.skill.trim().is_empty() {
        return Err(ApiError::BadRequest("flow skill is required".to_string()));
    }
    let id = uuid::Uuid::new_v4().to_string();
    Ok(Flow {
        id: id.clone(),
        system_id: Some(system_id.to_string()),
        name: flow.name.trim().to_string(),
        skill: flow.skill.trim().to_string(),
        mermaid_flowchart: flow
            .mermaid_flowchart
            .as_deref()
            .map(validate_mermaid_flowchart)
            .transpose()?
            .unwrap_or_default(),
        report_ids: Vec::new(),
        manual_report_ids: Vec::new(),
        report_snapshots: Vec::new(),
        root_id: id,
        version: 1,
        supersedes_id: None,
        is_active: true,
        created_at: now_iso(),
    })
}

/// Performs the `imported_environment` internal operation.
fn imported_environment(
    key: &str,
    environment: &WorkspaceExportEnvironment,
    system: &System,
) -> Result<DeploymentEnvironment, ApiError> {
    if key.trim().is_empty() || environment.prompt.trim().is_empty() {
        return Err(ApiError::BadRequest(
            "environment key and prompt are required".to_string(),
        ));
    }
    Ok(DeploymentEnvironment {
        reference: EnvironmentRef::parse(system.id.clone(), key).map_err(ApiError::BadRequest)?,
        system_name: Some(system.name.clone()),
        prompt: environment.prompt.trim().to_string(),
    })
}
