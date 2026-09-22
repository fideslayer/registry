use super::{contracts::{WorkspaceImportPlan, WorkspaceImportPlanAction}, build_workspace_import_plan};
use crate::modules::api::service::{ApiError, AppState};
use super::super::export::WorkspaceImport;

impl WorkspaceImportPlan {
    /// Renders every proposed write; only a unique whole-Flow no-op is exempt.
    pub(crate) async fn validate_flow_budgets(&self) -> Result<(), ApiError> {
        for flow in &self.flows {
            if !matches!(flow.action, WorkspaceImportPlanAction::Unchanged) {
                crate::modules::api::service::flows_route_service::instructions_budget::validate_instructions(&flow.instructions).await?;
            }
        }
        Ok(())
    }

    /// Identifies no-op records from this authoritative transaction-local projection.
    pub(crate) fn unchanged_flow_ids(&self) -> std::collections::HashSet<String> {
        self.flows.iter().filter(|flow| matches!(flow.action, WorkspaceImportPlanAction::Unchanged))
            .filter_map(|flow| flow.id.clone()).collect()
    }
}

/// Rechecks the rendered projection on the caller-owned serializable transaction.
/// An unchanged-to-write race must retry validation, never inherit an exemption.
pub(crate) fn require_fingerprint(
    state: &AppState, workspace_id: &str, request: &WorkspaceImport, expected: &str,
) -> Result<(), ApiError> {
    let (_, current) = build_workspace_import_plan(state, workspace_id, request)?;
    if current != expected {
        return Err(ApiError::Conflict("import changed during validation; retry with a new plan".to_string()));
    }
    Ok(())
}
