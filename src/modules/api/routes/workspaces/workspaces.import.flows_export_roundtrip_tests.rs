//! Proves a Flow's portable content survives an actual export/import roundtrip: the same
//! `export_systems` projection used by the export route, reconciled by `imported_flow`.
use std::collections::HashSet;

use super::super::super::super::export::export_systems;
use super::imported_flow;
use crate::modules::api::service::{
    systems_route::{ApprovalScope, PrGateApproval, System},
    Flow,
};
use crate::modules::api::tags::Tags;

#[test]
fn exported_flow_content_survives_import_reconciliation() {
    let system = System {
        id: "system-1".to_string(),
        name: "System".to_string(),
        workspace_id: "workspace-1".to_string(),
        pr_gate_approval: PrGateApproval::default(),
        approval_scope: ApprovalScope::default(),
        pr_gate_enforcement: true,
        plan_approval: Default::default(),
    };
    let original = Flow {
        id: "flow-1".to_string(),
        system_id: Some("system-1".to_string()),
        name: "Checkout purchase".to_string(),
        instructions: "Verify checkout".to_string(),
        mermaid_flowchart: "flowchart TD\n    Start --> Complete".to_string(),
        report_ids: Vec::new(),
        tags: Tags::try_from(vec!["smoke".to_string(), "checkout".to_string()])
            .expect("valid tags"),
        created_at: "2026-08-12T00:00:00Z".to_string(),
    };

    let exported = export_systems(
        vec![system],
        std::slice::from_ref(&original),
        &[],
        &HashSet::new(),
    );
    let exported_flow = &exported[0].flows[0];

    let imported = imported_flow(exported_flow, "system-1", &[]).expect("valid import");

    assert_eq!(imported.name, original.name);
    assert_eq!(imported.instructions, original.instructions);
    assert_eq!(imported.mermaid_flowchart, original.mermaid_flowchart);
    assert_eq!(imported.tags, original.tags);
}

#[test]
fn exported_flow_reimported_into_matching_flow_preserves_identity() {
    let system = System {
        id: "system-1".to_string(),
        name: "System".to_string(),
        workspace_id: "workspace-1".to_string(),
        pr_gate_approval: PrGateApproval::default(),
        approval_scope: ApprovalScope::default(),
        pr_gate_enforcement: true,
        plan_approval: Default::default(),
    };
    let original = Flow {
        id: "flow-1".to_string(),
        system_id: Some("system-1".to_string()),
        name: "Checkout purchase".to_string(),
        instructions: "Verify checkout".to_string(),
        mermaid_flowchart: String::new(),
        report_ids: vec!["report-1".to_string()],
        tags: Tags::default(),
        created_at: "2026-08-12T00:00:00Z".to_string(),
    };

    let exported = export_systems(
        vec![system],
        std::slice::from_ref(&original),
        &[],
        &HashSet::new(),
    );
    let exported_flow = &exported[0].flows[0];

    let reimported = imported_flow(exported_flow, "system-1", std::slice::from_ref(&original))
        .expect("valid import");

    assert_eq!(reimported.id, original.id);
    assert_eq!(reimported.report_ids, original.report_ids);
    assert_eq!(reimported.created_at, original.created_at);
}
