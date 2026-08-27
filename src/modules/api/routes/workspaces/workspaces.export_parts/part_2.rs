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
    let (flows, environments) =
        state.with_db(|db| Ok((load_flows(db)?, load_environment_settings(db)?.environments)))?;

    Ok(Json(WorkspaceExport {
        version: 2,
        systems: visible_systems
            .into_iter()
            .map(|system| export_system(system, &flows, &environments))
            .collect(),
    }))
}

/// Performs the `export_system` internal operation.
fn export_system(
    system: System,
    flows: &[Flow],
    environments: &[DeploymentEnvironment],
) -> WorkspaceExportSystem {
    let id = system.id;
    WorkspaceExportSystem {
        name: system.name,
        flows: flows
            .iter()
            .filter(|flow| flow.system_id.as_deref() == Some(id.as_str()))
            .map(|flow| WorkspaceExportFlow {
                name: flow.name.clone(),
                skill: flow.skill.clone(),
                mermaid_flowchart: (!flow.mermaid_flowchart.is_empty())
                    .then(|| flow.mermaid_flowchart.clone()),
            })
            .collect(),
        environments: environments
            .iter()
            .filter(|environment| environment.reference.system_id() == id.as_str())
            .map(|environment| {
                (
                    environment.reference.key().as_str().to_string(),
                    WorkspaceExportEnvironment {
                        prompt: environment.prompt.clone(),
                    },
                )
            })
            .collect(),
    }
}
