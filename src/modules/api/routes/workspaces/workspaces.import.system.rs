use super::super::super::export::WorkspaceExportSystem;
use crate::modules::api::service::{
    systems_create::required_system_name,
    systems_repository::load_system_by_workspace_and_name, ApiError, AppState,
    systems_route::{ApprovalScope, PrGateApproval, System},
};

/// Loads an existing System or materializes a new one for an import document.
pub(super) fn imported_system(
    state: &AppState,
    workspace_id: &str,
    imported: &WorkspaceExportSystem,
) -> Result<System, ApiError> {
    let name = required_system_name(&imported.name)?;
    PrGateApproval::refuse_human_review(Some(imported.pr_gate_approval))?;
    Ok(load_system_by_workspace_and_name(state, workspace_id, &name)?.unwrap_or_else(|| System {
        id: uuid::Uuid::new_v4().to_string(),
        name,
        workspace_id: workspace_id.to_string(),
        pr_gate_approval: imported.pr_gate_approval,
        approval_scope: ApprovalScope::default(),
        pr_gate_enforcement: true,
        plan_approval: Default::default(),
    }))
}
