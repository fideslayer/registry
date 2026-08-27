/// Performs the `approve_plan` internal operation.
fn approve_plan(
    state: &AppState,
    workspace_id: &str,
    plan_id: &str,
    stored: super::import_plan::StoredWorkspaceImportPlan,
) -> Result<WorkspaceImportDecisionResult, ApiError> {
    let (current, fingerprint) =
        build_workspace_import_plan(state, workspace_id, &stored.document)?;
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
    let result = match apply_workspace_import(state, workspace_id, stored.document) {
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
