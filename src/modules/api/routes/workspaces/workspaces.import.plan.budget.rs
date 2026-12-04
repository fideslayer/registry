use super::super::export::WorkspaceImport;
use super::{
    build_workspace_import_plan,
    contracts::{WorkspaceImportPlan, WorkspaceImportPlanAction, WorkspaceImportPlanWarning},
};
use crate::modules::api::service::flows_route_service::instructions_budget::{
    measure_instructions_rows, VISIBLE_ROW_LIMIT,
};
use crate::modules::api::service::{ApiError, AppState};

impl WorkspaceImportPlan {
    /// Measures every proposed write; over-budget Flows become warnings, not failures.
    /// Renderer and size failures still return an error.
    pub(crate) async fn measure_flow_budgets(&mut self) -> Result<(), ApiError> {
        let mut warnings = Vec::new();
        for flow in &self.flows {
            if !matches!(flow.action, WorkspaceImportPlanAction::Unchanged) {
                let rows = measure_instructions_rows(&flow.instructions).await?;
                if rows > VISIBLE_ROW_LIMIT {
                    warnings.push(WorkspaceImportPlanWarning {
                        code: "flow_instructions_budget".to_string(),
                        system: flow.system.clone(),
                        flow: flow.name.clone(),
                        rows,
                        limit: VISIBLE_ROW_LIMIT,
                        message: format!(
                            "{} renders {rows}/{VISIBLE_ROW_LIMIT} lines. Keep each Flow very specific: one behavior and one outcome. Split extra steps into their own Flows and compose them with /flow: references.",
                            flow.name
                        ),
                    });
                }
            }
        }
        self.warnings = warnings;
        Ok(())
    }

    /// Identifies no-op records from this authoritative transaction-local projection.
    pub(crate) fn unchanged_flow_ids(&self) -> std::collections::HashSet<String> {
        self.flows
            .iter()
            .filter(|flow| matches!(flow.action, WorkspaceImportPlanAction::Unchanged))
            .filter_map(|flow| flow.id.clone())
            .collect()
    }
}

/// Rechecks the rendered projection on the caller-owned serializable transaction.
/// An unchanged-to-write race must retry validation, never inherit an exemption.
pub(crate) fn require_fingerprint(
    state: &AppState,
    workspace_id: &str,
    request: &WorkspaceImport,
    expected: &str,
) -> Result<(), ApiError> {
    let (_, current) = build_workspace_import_plan(state, workspace_id, request)?;
    if current != expected {
        return Err(ApiError::Conflict(
            "import changed during validation; retry with a new plan".to_string(),
        ));
    }
    Ok(())
}
