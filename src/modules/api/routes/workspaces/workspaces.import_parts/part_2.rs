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
