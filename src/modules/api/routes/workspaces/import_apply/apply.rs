use super::super::super::export::{WorkspaceImport, WorkspaceImportResult};
use super::{
    preparation::prepare_import, resources::persist_imported_resources,
    shared_environments::persist_imported_shared_environments,
    systems::persist_imported_systems, validation::validate_import_version,
};
use crate::modules::api::service::{ApiError, AppState};

#[cfg(test)]
/// Validates and applies one Registry-owned workspace import.
pub(crate) fn apply_workspace_import(
    state: &AppState,
    workspace_id: &str,
    request: &WorkspaceImport,
) -> Result<WorkspaceImportResult, ApiError> {
    super::transaction::import_transaction(state, |transaction| {
        apply_workspace_import_in_transaction(transaction, workspace_id, request)
    })
}

/// Applies resources on an already isolated import transaction.
pub(crate) fn apply_workspace_import_in_transaction(
    state: &AppState,
    workspace_id: &str,
    request: &WorkspaceImport,
) -> Result<WorkspaceImportResult, ApiError> {
    validate_import_version(&request.version)?;
    let (plan, _) = super::super::super::import_plan::build_workspace_import_plan(
        state,
        workspace_id,
        request,
    )?;
    if !plan.valid {
        return Err(ApiError::Conflict(
            "import is blocked by ambiguous identities or ownership".to_string(),
        ));
    }
    let prepared = prepare_import(state, workspace_id, &request.systems)?;
    let systems = persist_imported_systems(state, workspace_id, &prepared)?;
    persist_imported_resources(state, workspace_id, &prepared, &plan.unchanged_flow_ids())?;
    persist_imported_shared_environments(state, workspace_id, &request.shared_environments)?;
    Ok(WorkspaceImportResult {
        workspace_id: workspace_id.to_string(),
        systems,
        warnings: Vec::new(),
    })
}
