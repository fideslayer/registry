#[test]
fn create_request_preserves_optional_create_metadata() {
    let request: super::CreateFlowRequest = serde_json::from_value(serde_json::json!({
        "system_id": "system-1",
        "name": null,
        "instructions": "Verify checkout",
        "mermaid_flowchart": null
    }))
    .expect("create request deserialization");

    assert_eq!(request.system_id.as_deref(), Some("system-1"));
    assert_eq!(request.name, None);
    assert_eq!(request.instructions, "Verify checkout");
    assert_eq!(request.mermaid_flowchart, None);
    assert_eq!(request.report_ids.len(), 0);
}
