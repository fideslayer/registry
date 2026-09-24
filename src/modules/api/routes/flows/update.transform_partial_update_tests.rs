use super::super::{flow_for_update_request, Flow};

#[test]
fn flow_for_update_request_changes_only_supplied_fields() {
    let request = serde_json::from_value(
        serde_json::json!({ "name": "Checkout purchase", "tags": ["smoke", "SMOKE"] }),
    )
        .expect("partial update request");
    let updated = flow_for_update_request(
        Flow {
            id: "flow-1".to_string(),
            system_id: Some("system-1".to_string()),
            name: "Original flow".to_string(),
            instructions: "Verify checkout".to_string(),
            mermaid_flowchart: String::new(),
            report_ids: Vec::new(),
            tags: Vec::new(),
            created_at: "2026-08-12T00:00:00Z".to_string(),
        },
        &request,
    )
    .expect("valid partial update request");

    assert_eq!(updated.name, "Checkout purchase");
    assert_eq!(updated.tags, ["smoke"]);
    assert_eq!(updated.instructions, "Verify checkout");
}