use super::{
    contracts::{
        WorkspaceImportPlanAction, WorkspaceImportPlanBlocker, WorkspaceImportPlanEnvironment,
        WorkspaceImportPlanSummary,
    },
    identity::environment_blocker,
};
use crate::modules::api::service::{
    load_environment_settings, ApiError, AppState, DeploymentEnvironment,
};

/// Loads stored Environments whose owning System still exists.
pub(super) fn load_existing_environments(
    state: &AppState,
    workspace_id: &str,
) -> Result<Vec<DeploymentEnvironment>, ApiError> {
    let persisted_systems = crate::modules::api::service::systems_repository::load_systems(state)?;
    let environments = state
        .with_db(|db| load_environment_settings(db, workspace_id))?
        .environments
        .into_iter()
        .filter(|environment| {
            persisted_systems
                .iter()
                .any(|system| environment.reference.scoped_system_id() == Some(system.id.as_str()))
        })
        .collect::<Vec<_>>();
    Ok(environments)
}

/// Projects one imported Environment and records its planned action or ownership blocker.
pub(super) fn project_environment(
    proposed: DeploymentEnvironment,
    system_name: &str,
    existing_environments: &[DeploymentEnvironment],
    summary: &mut WorkspaceImportPlanSummary,
    blockers: &mut Vec<WorkspaceImportPlanBlocker>,
) -> WorkspaceImportPlanEnvironment {
    let key = proposed.reference.key().as_str().to_string();
    let current = existing_environments
        .iter()
        .find(|environment| environment.reference.key() == proposed.reference.key());
    let action = match current {
        None => {
            summary.environments_create += 1;
            WorkspaceImportPlanAction::Create
        }
        Some(existing)
            if existing.reference.scoped_system_id() != proposed.reference.scoped_system_id() =>
        {
            summary.conflicts += 1;
            blockers.push(environment_blocker(&key, system_name, existing.system_name.as_deref()));
            WorkspaceImportPlanAction::Conflict
        }
        Some(existing) if existing.prompt == proposed.prompt => {
            summary.environments_unchanged += 1;
            WorkspaceImportPlanAction::Unchanged
        }
        Some(_) => {
            summary.environments_update += 1;
            WorkspaceImportPlanAction::Update
        }
    };
    WorkspaceImportPlanEnvironment {
        system: system_name.to_string(),
        key,
        current_system: current.and_then(|value| value.system_name.clone()),
        current_prompt: current.map(|value| value.prompt.clone()),
        proposed_prompt: proposed.prompt,
        action,
    }
}
