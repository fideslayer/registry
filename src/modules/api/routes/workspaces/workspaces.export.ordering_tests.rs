use std::collections::HashSet;
use crate::modules::api::service::{
    systems_route::{ApprovalScope, PrGateApproval, System},
    DeploymentEnvironment, EnvironmentRef,
};

use std::collections::BTreeMap;

use super::{
    projection::export_systems, WorkspaceExport, WorkspaceExportSystem, WORKSPACE_TRANSFER_VERSION,
};

/// Exports equivalent data with reversed source order and regenerated System IDs.
fn bytes(reversed: bool) -> Vec<u8> {
    let mut systems = Vec::new();
    let mut environments = Vec::new();
    for (index, (name, prompt)) in [("same", "z"), ("same", "a"), ("Same", "x")]
        .into_iter()
        .enumerate()
    {
        let number = if reversed { 10 - index } else { index + 1 };
        let id = uuid::Uuid::from_u128(u128::try_from(number).unwrap());
        systems.push(System {
            id: id.to_string(),
            name: name.to_string(),
            workspace_id: "ignored".to_string(),
            pr_gate_approval: PrGateApproval::default(),
            approval_scope: ApprovalScope::default(),
            pr_gate_enforcement: true,
            plan_approval: Default::default(),
        });
        for key in ["zulu", "alpha"] {
            environments.push(DeploymentEnvironment {
                reference: EnvironmentRef::parse(id, key).unwrap(),
                system_name: None,
                prompt: prompt.to_string(),
            });
        }
    }
    if reversed {
        systems.reverse();
        environments.reverse();
    }
    serde_json::to_vec(&WorkspaceExport {
        version: WORKSPACE_TRANSFER_VERSION,
        systems: export_systems(systems, &[], &environments, &HashSet::new()),
    })
    .unwrap()
}

#[test]
fn workspace_bytes_ignore_system_ids_and_environment_insertion_order() {
    assert_eq!(bytes(false), bytes(true));
    assert_eq!(
        String::from_utf8(bytes(false)).unwrap(),
        concat!(
            r#"{"version":"2.0.0","systems":[{"name":"Same","environments":{"alpha":{"prompt":"x"},"zulu":{"prompt":"x"}},"flows":[]},"#,
            r#"{"name":"same","environments":{"alpha":{"prompt":"a"},"zulu":{"prompt":"a"}},"flows":[]},"#,
            r#"{"name":"same","environments":{"alpha":{"prompt":"z"},"zulu":{"prompt":"z"}},"flows":[]}]}"#,
        )
    );
}

#[test]
fn empty_workspace_has_stable_exact_bytes() {
    assert_eq!(
        serde_json::to_vec(&WorkspaceExport {
            version: WORKSPACE_TRANSFER_VERSION,
            systems: export_systems(Vec::new(), &[], &[], &HashSet::new()),
        })
        .unwrap(),
        br#"{"version":"2.0.0","systems":[]}"#
    );
}

#[test]
fn gate_rule_is_written_only_when_not_default() {
    use crate::modules::api::service::systems_route::PrGateApproval;
    let mut system = WorkspaceExportSystem {
        name: "Gated".to_string(),
        pr_gate_approval: PrGateApproval::default(),
        environments: BTreeMap::new(),
        dismiss_stale_approvals: true,
        flows: Vec::new(),
    };
    system.pr_gate_approval = PrGateApproval::HumanReview;
    let gated = serde_json::to_value(&system).expect("export JSON");
    assert_eq!(gated["pr_gate_approval"], "human_review");
    system.pr_gate_approval = PrGateApproval::AgentResult;
    let default = serde_json::to_value(&system).expect("export JSON");
    assert!(default.get("pr_gate_approval").is_none());
}
