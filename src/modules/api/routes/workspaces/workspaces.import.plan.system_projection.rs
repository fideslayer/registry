use super::contracts::{
    WorkspaceImportPlanAction, WorkspaceImportPlanSummary, WorkspaceImportPlanSystem,
};
use crate::modules::api::service::{
    systems_repository::load_system_by_workspace_and_name, systems_route::System, ApiError,
    AppState,
};

/// Projects one imported System and records whether the target Workspace reuses it.
pub(super) fn project_system(
    state: &AppState,
    workspace_id: &str,
    system: &System,
    dismiss_stale_approvals: bool,
    summary: &mut WorkspaceImportPlanSummary,
) -> Result<WorkspaceImportPlanSystem, ApiError> {
    let action = if load_system_by_workspace_and_name(state, workspace_id, &system.name)?.is_some()
    {
        summary.systems_reuse += 1;
        WorkspaceImportPlanAction::Reuse
    } else {
        summary.systems_create += 1;
        WorkspaceImportPlanAction::Create
    };
    let id =
        load_system_by_workspace_and_name(state, workspace_id, &system.name)?.map(|entry| entry.id);
    Ok(WorkspaceImportPlanSystem {
        id,
        name: system.name.clone(),
        dismiss_stale_approvals,
        action,
    })
}
