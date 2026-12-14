use crate::modules::api::routes::openapi::openapi_document;

#[test]
fn flow_openapi_schemas_preserve_field_constraints() {
    let document = openapi_document();
    let request_schema = &document["components"]["schemas"]["UpdateFlowRequest"];
    assert_eq!(request_schema["type"], "object");
    assert_eq!(request_schema["required"], serde_json::Value::Null);
    assert_eq!(
        request_schema["properties"]["report_ids"]["type"],
        serde_json::json!(["array", "null"])
    );
    for field in ["name", "instructions"] {
        assert_eq!(
            request_schema["properties"][field]["type"],
            serde_json::json!(["string", "null"])
        );
        assert_eq!(request_schema["properties"][field]["minLength"], 1);
    }
    for schema_name in [
        "Flow",
        "CreateFlowRequest",
        "UpdateFlowRequest",
        "McpFlowCreateRequest",
    ] {
        let schema = &document["components"]["schemas"][schema_name];
        let source = if schema_name == "Flow" {
            &schema["properties"]["mermaid_flowchart"]
        } else {
            &document["components"]["schemas"]["MermaidFlowchart"]
        };
        assert_eq!(source["type"], "string");
        if schema_name == "Flow" {
            assert_eq!(source["minLength"], 1);
            assert_eq!(source["maxLength"], 20480);
        } else if schema_name == "CreateFlowRequest" {
            let constraints = &schema["properties"]["mermaid_flowchart"]["oneOf"][1]["allOf"][1];
            assert_eq!(constraints["minLength"], 1);
            assert_eq!(constraints["maxLength"], 20480);
        }
        assert!(schema["required"]
            .as_array()
            .is_none_or(|required| !required.contains(&serde_json::json!("mermaid_flowchart"))));
    }
}
