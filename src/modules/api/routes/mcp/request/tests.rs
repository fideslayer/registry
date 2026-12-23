use super::McpFlowCreateRequest;

#[test]
fn mermaid_source_preserves_omitted_null_and_string_decoding() {
    for value in [
        serde_json::Value::Null,
        serde_json::json!("flowchart TD\nA --> B"),
    ] {
        let mut body = serde_json::json!({
            "capability_token": "test", "system_id": "system-1",
            "selected_flows": [], "instructions": "Verify checkout"
        });
        let omitted: McpFlowCreateRequest = serde_json::from_value(body.clone()).unwrap();
        assert!(omitted.mermaid_flowchart.is_none());
        body["mermaid_flowchart"] = value.clone();
        let parsed: McpFlowCreateRequest = serde_json::from_value(body).unwrap();
        assert_eq!(
            serde_json::to_value(parsed.mermaid_flowchart).unwrap(),
            value
        );
    }
}
