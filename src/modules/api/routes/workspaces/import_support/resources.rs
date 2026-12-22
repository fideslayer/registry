use std::collections::HashSet;

use super::{environments::merge_imported_environment, preparation::PreparedImportSystem};
use crate::modules::api::service::{
    load_environment_settings, save_environment_settings, save_flow,
    systems_repository::load_systems, systems_route::System, ApiError, AppState,
    EnvironmentSettings,
};

/// Persists reconciled children on the caller-owned import transaction.
pub(super) fn persist_imported_resources(
    state: &AppState,
    workspace_id: &str,
    prepared: &[(System, PreparedImportSystem)],
    unchanged_flow_ids: &HashSet<String>,
) -> Result<(), ApiError> {
    let persisted_system_ids = load_systems(state)?
        .into_iter()
        .map(|system| system.id)
        .collect::<HashSet<_>>();
    state.with_db(|db| {
        let mut environments = load_environment_settings(db, workspace_id)?
            .environments
            .into_iter()
            .filter(|environment| {
                environment
                    .reference
                    .scoped_system_id()
                    .is_some_and(|id| persisted_system_ids.contains(id))
            })
            .collect::<Vec<_>>();
        for (_, system_data) in prepared {
            for flow in &system_data.flows {
                if !unchanged_flow_ids.contains(&flow.id) {
                    save_flow(db, flow)?;
                }
            }
            for environment in &system_data.environments {
                merge_imported_environment(&mut environments, environment)?;
            }
        }
        save_environment_settings(db, workspace_id, &EnvironmentSettings { environments })
    })?;
    Ok(())
}
