use super::{stored_run, CreateRunOptions};
use crate::modules::api::service::{Flow, ReportSnapshot};

#[test]
fn stored_run_copies_immutable_report_definitions_from_the_flow_version() {
    let flow = Flow {
        id: "flow-version-2".to_string(),
        system_id: Some("system-1".to_string()),
        name: "Checkout".to_string(),
        skill: "/report: Checkout evidence".to_string(),
        mermaid_flowchart: String::new(),
        report_ids: vec!["report-1".to_string()],
        manual_report_ids: Vec::new(),
        report_snapshots: vec![ReportSnapshot {
            id: "report-1".to_string(),
            name: "Checkout evidence".to_string(),
            description: None,
            template: serde_json::json!({"questions": ["Did checkout complete?"]}),
            updated_at: "2026-08-26T00:00:00Z".to_string(),
        }],
        root_id: "flow-root".to_string(),
        version: 2,
        supersedes_id: Some("flow-version-1".to_string()),
        is_active: true,
        created_at: "2026-08-26T00:00:00Z".to_string(),
    };

    let stored = stored_run(&flow, CreateRunOptions { environment: None });

    assert_eq!(stored.run.flow_id, "flow-version-2");
    assert_eq!(stored.run.report_snapshots, flow.report_snapshots);
}
