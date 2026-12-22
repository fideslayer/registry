use super::super::super::export::WorkspaceExportSystem;
use super::{environment::imported_environment, flows::imported_flow, system::imported_system};
use crate::modules::api::service::{
    systems_route::System, ApiError, AppState, DeploymentEnvironment, Flow,
};

/// Validated resources prepared for one imported System without persistence.
pub(crate) struct PreparedImportSystem {
    /// Reconciled Flow records that applying the import would create or update.
    pub(crate) flows: Vec<Flow>,
    /// Environment records that applying the import would create or reuse.
    pub(crate) environments: Vec<DeploymentEnvironment>,
    /// Whether applying the import makes a new commit dismiss the PR approval.
    pub(crate) dismiss_stale_approvals: bool,
}

/// Validates and materializes import records without persisting them.
pub(crate) fn prepare_import(
    state: &AppState,
    workspace_id: &str,
    systems: &[WorkspaceExportSystem],
) -> Result<Vec<(System, PreparedImportSystem)>, ApiError> {
    systems
        .iter()
        .map(|imported| prepare_system(state, workspace_id, imported))
        .collect()
}

/// Validates and materializes the resources owned by one imported System.
fn prepare_system(
    state: &AppState,
    workspace_id: &str,
    imported: &WorkspaceExportSystem,
) -> Result<(System, PreparedImportSystem), ApiError> {
    let system = imported_system(state, workspace_id, imported)?;
    let existing = state.with_db(crate::modules::api::service::load_flows)?;
    let flows = imported
        .flows
        .iter()
        .map(|flow| imported_flow(flow, &system.id, &existing))
        .collect::<Result<Vec<_>, _>>()?;
    let environments = imported
        .environments
        .iter()
        .map(|(key, environment)| imported_environment(key, environment, &system))
        .collect::<Result<Vec<_>, _>>()?;
    let dismiss_stale_approvals = imported.dismiss_stale_approvals;
    Ok((
        system,
        PreparedImportSystem {
            flows,
            environments,
            dismiss_stale_approvals,
        },
    ))
}
