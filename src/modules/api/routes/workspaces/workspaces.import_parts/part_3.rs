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
    Ok(Flow {
        id: uuid::Uuid::new_v4().to_string(),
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
