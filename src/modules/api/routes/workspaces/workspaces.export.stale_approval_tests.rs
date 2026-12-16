use std::collections::{BTreeMap, HashSet};

use super::{projection::export_system, WorkspaceExportSystem};
use crate::modules::api::service::systems_route::{PrGateApproval, ApprovalScope, System};

/// Builds an exported System whose only varying field is the stale approval choice.
fn exported(dismiss_stale_approvals: bool) -> WorkspaceExportSystem {
    WorkspaceExportSystem {
        name: "System".to_string(),
        pr_gate_approval: PrGateApproval::default(),
        environments: BTreeMap::new(),
        dismiss_stale_approvals,
        flows: Vec::new(),
    }
}

#[test]
fn stale_approval_choice_is_omitted_only_at_its_default() {
    let default = serde_json::to_value(exported(true)).unwrap();
    assert!(default.get("dismiss_stale_approvals").is_none());
    let keep = serde_json::to_value(exported(false)).unwrap();
    assert_eq!(keep["dismiss_stale_approvals"], serde_json::json!(false));
}

#[test]
fn missing_stale_approval_choice_defaults_to_dismissing() {
    let imported: WorkspaceExportSystem = serde_json::from_value(serde_json::json!({
        "name": "System",
        "environments": {},
        "flows": [],
    }))
    .unwrap();
    assert!(imported.dismiss_stale_approvals);
}

#[test]
fn export_keeps_approval_only_for_listed_systems() {
    let system = |id: &str| System {
        id: id.to_string(),
        name: "System".to_string(),
        workspace_id: "workspace".to_string(),
        pr_gate_approval: PrGateApproval::default(),
        approval_scope: ApprovalScope::default(),
        pr_gate_enforcement: true,
        plan_approval: Default::default(),
    };
    let kept = HashSet::from(["kept".to_string()]);
    assert!(!export_system(system("kept"), &[], &[], &kept).dismiss_stale_approvals);
    assert!(export_system(system("other"), &[], &[], &kept).dismiss_stale_approvals);
}
