use super::super::super::export::WorkspaceExportSystem;
use crate::modules::api::service::{
    systems_create::required_system_name,
    systems_repository::load_system_by_workspace_and_name, ApiError, AppState,
    systems_route::{PrGateApproval, System},
};

/// Loads an existing System or materializes a new one for an import document.
pub(super) fn imported_system(
    state: &AppState,
    workspace_id: &str,
    imported: &WorkspaceExportSystem,
) -> Result<System, ApiError> {
    let name = required_system_name(&imported.name)?;
    if matches!(imported.pr_gate_approval, PrGateApproval::HumanReview) {
        // Same rule as the System update endpoint: no reviewer identity until #290.
        return Err(ApiError::UnprocessableEntity(
            "human_review needs reviewer identity, see #290".to_string(),
        ));
    }
    Ok(load_system_by_workspace_and_name(state, workspace_id, &name)?.unwrap_or_else(|| System {
        id: uuid::Uuid::new_v4().to_string(),
        name,
        workspace_id: workspace_id.to_string(),
        pr_gate_approval: imported.pr_gate_approval,
    }))
}
