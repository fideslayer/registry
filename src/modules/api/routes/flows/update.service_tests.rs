use super::{flow_for_update_request, Flow, UpdateFlowRequest};

#[test]
fn flow_for_update_request_preserves_identity_and_system() {
    let updated = flow_for_update_request(
        Flow {
            id: "flow-1".to_string(),
            system_id: Some("system-1".to_string()),
            name: "Original flow".to_string(),
            skill: "Verify checkout".to_string(),
            mermaid_flowchart: String::new(),
            report_ids: Vec::new(),
            manual_report_ids: Vec::new(),
            report_snapshots: Vec::new(),
            root_id: String::new(),
            version: 1,
            supersedes_id: None,
            is_active: true,
            created_at: "2026-08-12T00:00:00Z".to_string(),
        },
        &UpdateFlowRequest {
            name: Some("Checkout purchase".to_string()),
            skill: Some("Verify a customer can complete a purchase".to_string()),
            mermaid_flowchart: None,
            report_ids: None,
        },
    )
    .expect("valid update request");

    assert_eq!(updated.id, "flow-1");
    assert_eq!(updated.system_id.as_deref(), Some("system-1"));
    assert_eq!(updated.created_at, "2026-08-12T00:00:00Z");
    assert_eq!(updated.name, "Checkout purchase");
    assert_eq!(updated.skill, "Verify a customer can complete a purchase");
}

#[test]
fn flow_for_update_request_changes_only_supplied_fields() {
    let request = serde_json::from_value(serde_json::json!({ "name": "Checkout purchase" }))
        .expect("partial update request");
    let updated = flow_for_update_request(
        Flow {
            id: "flow-1".to_string(),
            system_id: Some("system-1".to_string()),
            name: "Original flow".to_string(),
            skill: "Verify checkout".to_string(),
            mermaid_flowchart: String::new(),
            report_ids: Vec::new(),
            manual_report_ids: Vec::new(),
            report_snapshots: Vec::new(),
            root_id: String::new(),
            version: 1,
            supersedes_id: None,
            is_active: true,
            created_at: "2026-08-12T00:00:00Z".to_string(),
        },
        &request,
    )
    .expect("valid partial update request");

    assert_eq!(updated.name, "Checkout purchase");
    assert_eq!(updated.skill, "Verify checkout");
}
