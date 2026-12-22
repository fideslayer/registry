use super::preparation::PreparedImportSystem;
use crate::modules::api::service::{
    systems_repository::{
        load_system_by_workspace_and_name, save_system, set_dismiss_stale_approvals,
    },
    systems_route::System,
    ApiError, AppState,
};

/// Persists Systems that do not already exist by workspace and name.
pub(super) fn persist_imported_systems(
    state: &AppState,
    workspace_id: &str,
    prepared: &[(System, PreparedImportSystem)],
) -> Result<Vec<System>, ApiError> {
    for (system, prepared) in prepared {
        if load_system_by_workspace_and_name(state, workspace_id, &system.name)?.is_none() {
            save_system(state, system)?;
        }
        set_dismiss_stale_approvals(state, &system.id, prepared.dismiss_stale_approvals)?;
    }
    Ok(prepared.iter().map(|(system, _)| system.clone()).collect())
}
