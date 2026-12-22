use super::{
    contracts::WorkspaceImportDecisionResult,
    super::{
        import::{apply_workspace_import_in_transaction, import_transaction},
        import_plan::{build_workspace_import_plan, transition_plan, StoredWorkspaceImportPlan},
    },
};
use crate::modules::api::service::{ApiError, AppState};

/// Revalidates and applies an approved workspace-import plan.
pub(super) fn approve_plan(
    state: &AppState,
    workspace_id: &str,
    plan_id: &str,
    stored: &StoredWorkspaceImportPlan,
) -> Result<WorkspaceImportDecisionResult, ApiError> {
    import_transaction(state, |transaction| approve_in_transaction(transaction, workspace_id, plan_id, stored))
}

/// Revalidates, applies, and records approval atomically.
fn approve_in_transaction(
    state: &AppState, workspace_id: &str, plan_id: &str, stored: &StoredWorkspaceImportPlan,
) -> Result<WorkspaceImportDecisionResult, ApiError> {
    let (current, fingerprint) = build_workspace_import_plan(state, workspace_id, &stored.document)?;
    if !current.valid {
        return Err(ApiError::Conflict(
            "import plan is blocked by current Registry state".to_string(),
        ));
    }
    if fingerprint != stored.fingerprint {
        return Err(ApiError::Conflict(
            "import plan is stale; create a new plan before approving".to_string(),
        ));
    }

    transition_plan(state, plan_id, workspace_id, "pending", "applying")?;
    let result = match apply_workspace_import_in_transaction(state, workspace_id, &stored.document) {
        Ok(result) => result,
        Err(error) => {
            drop(transition_plan(
                state,
                plan_id,
                workspace_id,
                "applying",
                "pending",
            ));
            return Err(error);
        }
    };
    transition_plan(state, plan_id, workspace_id, "applying", "applied")?;
    Ok(WorkspaceImportDecisionResult {
        plan_id: plan_id.to_string(),
        status: "applied".to_string(),
        result: Some(result),
    })
}
