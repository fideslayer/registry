use super::{
    contracts::{
        WorkspaceImportPlan, WorkspaceImportPlanAction, WorkspaceImportPlanSummary,
        WorkspaceImportPlanSystem,
    },
    identity::plan_fingerprint,
};

/// Builds a plan with one System whose only varying field is the stale approval choice.
fn plan_with_dismiss(dismiss_stale_approvals: bool) -> WorkspaceImportPlan {
    WorkspaceImportPlan {
        plan_id: String::new(),
        workspace_id: "workspace".to_string(),
        status: "pending".to_string(),
        valid: true,
        summary: WorkspaceImportPlanSummary::default(),
        systems: vec![WorkspaceImportPlanSystem {
            id: None,
            name: "System".to_string(),
            dismiss_stale_approvals,
            action: WorkspaceImportPlanAction::Create,
        }],
        flows: Vec::new(),
        environments: Vec::new(),
        blockers: Vec::new(),
        warnings: Vec::new(),
    }
}

#[test]
fn stale_approval_choice_changes_the_plan_fingerprint() {
    let dismissing = plan_fingerprint(&plan_with_dismiss(true)).unwrap();
    let keeping = plan_fingerprint(&plan_with_dismiss(false)).unwrap();
    assert_ne!(dismissing, keeping);
}
