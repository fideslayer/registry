use super::MermaidFlowchart;
use crate::modules::api::service::{CreateFlowRequest, UpdateFlowRequest};

#[test]
fn newtype_preserves_string_wire_format_without_enforcing_direction() {
    for source in [
        "flowchart LR\nA --> B",
        "flowchart RL\nA --> B",
        "flowchart TD\nA --> B",
        "",
        "invalid",
    ] {
        let value = serde_json::json!(source);
        let parsed: MermaidFlowchart = serde_json::from_value(value.clone()).unwrap();
        assert_eq!(&*parsed, source);
        assert_eq!(serde_json::to_value(parsed).unwrap(), value);
    }
    assert!(serde_json::from_value::<MermaidFlowchart>(
        serde_json::json!({"value": "flowchart LR"})
    )
    .is_err());
}

#[test]
fn request_fields_preserve_omitted_null_and_string_decoding() {
    for value in [
        serde_json::json!({}),
        serde_json::json!({"mermaid_flowchart": null}),
        serde_json::json!({"mermaid_flowchart": "flowchart TD\nA --> B"}),
    ] {
        let update: UpdateFlowRequest = serde_json::from_value(value.clone()).unwrap();
        let mut create_value = value;
        create_value["instructions"] = serde_json::json!("Verify checkout");
        let create: CreateFlowRequest = serde_json::from_value(create_value).unwrap();
        assert_eq!(create.mermaid_flowchart, update.mermaid_flowchart);
    }
}
