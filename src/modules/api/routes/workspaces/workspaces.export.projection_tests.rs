use std::collections::HashSet;

use crate::modules::api::service::{
    systems_route::{ApprovalScope, PrGateApproval, System},
    Flow,
};

use super::projection::{export_system, export_systems};

/// Builds a Flow whose internal identity must not determine portable ordering.
fn flow(id: &str, name: &str, instructions: &str, mermaid: &str) -> Flow {
    Flow {
        id: id.to_string(),
        system_id: Some("system".to_string()),
        name: name.to_string(),
        instructions: instructions.to_string(),
        mermaid_flowchart: mermaid.to_string(),
        report_ids: Vec::new(),
        tags: crate::modules::api::tags::Tags::default(),
        created_at: "ignored".to_string(),
    }
}

#[test]
fn flow_export_bytes_ignore_internal_identity_and_input_order() {
    let system = || System {
        id: "system".to_string(),
        name: "System".to_string(),
        workspace_id: "workspace".to_string(),
        pr_gate_approval: PrGateApproval::default(),
        approval_scope: ApprovalScope::default(),
        pr_gate_enforcement: true,
        plan_approval: Default::default(),
    };
    let mut flows = vec![
        flow("a", "same", "z\n  keep", ""),
        flow("b", "same", "a", "flowchart TD\nZ --> A"),
        flow("c", "same", "a", "flowchart TD\nA --> Z"),
        flow("d", "same", "a", ""),
        flow("e", "Same", "z", ""),
        flow("f", "same", "z\n  keep", ""),
    ];
    let export = export_system(system(), &flows, &[], &HashSet::new());
    let bytes = serde_json::to_vec(&export).unwrap();
    flows.reverse();
    for (index, flow) in flows.iter_mut().enumerate() {
        flow.id = format!("regenerated-{index}");
        flow.created_at = "changed".to_string();
    }
    assert_eq!(
        bytes,
        serde_json::to_vec(&export_system(system(), &flows, &[], &HashSet::new())).unwrap()
    );
    assert_eq!(export.flows[0].name, "Same");
    assert_eq!(export.flows[1].mermaid_flowchart, None);
    assert_eq!(
        export.flows[2].mermaid_flowchart.as_deref(),
        Some("flowchart TD\nA --> Z")
    );
    assert_eq!(export.flows[4].instructions, "z\n  keep");
}

#[test]
fn equal_system_names_compare_canonical_child_flows() {
    let systems = || {
        Vec::from(["a", "z"].map(|id| System {
            id: id.to_string(),
            name: "same".to_string(),
            workspace_id: String::new(),
            pr_gate_approval: PrGateApproval::default(),
            approval_scope: ApprovalScope::default(),
            pr_gate_enforcement: true,
            plan_approval: Default::default(),
        }))
    };
    let mut flows = vec![flow("1", "same", "z", ""), flow("2", "same", "a", "")];
    flows[0].system_id = Some("a".to_string());
    flows[1].system_id = Some("z".to_string());
    let exported = export_systems(systems(), &flows, &[], &HashSet::new());
    assert_eq!(exported[0].flows[0].instructions, "a");
    let mut reversed = systems();
    reversed.reverse();
    flows.reverse();
    assert_eq!(
        serde_json::to_vec(&exported).unwrap(),
        serde_json::to_vec(&export_systems(reversed, &flows, &[], &HashSet::new())).unwrap()
    );
}
