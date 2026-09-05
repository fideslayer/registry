use super::{
    preparation::prepare_import, resources::persist_imported_resources,
    systems::persist_imported_systems, validation::validate_import_version,
};
use super::super::super::export::{WorkspaceImport, WorkspaceImportResult};
use crate::modules::api::service::{ApiError, AppState};

/// Validates and applies one Registry-owned workspace import.
pub(crate) fn apply_workspace_import(
    state: &AppState,
    workspace_id: &str,
    request: &WorkspaceImport,
) -> Result<WorkspaceImportResult, ApiError> {
    validate_import_version(&request.version)?;
    let prepared = prepare_import(state, workspace_id, &request.systems)?;
    let systems = persist_imported_systems(state, workspace_id, &prepared)?;
    persist_imported_resources(state, &prepared)?;
    Ok(WorkspaceImportResult {
        workspace_id: workspace_id.to_string(),
        systems,
    })
}
