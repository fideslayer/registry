use crate::modules::api::routes::openapi::openapi_document;

#[test]
fn flow_authoring_descriptions_recommend_horizontal_without_enforcing_direction() {
    let document = openapi_document();
    for (path, method) in [
        ("/api/v1/flows/create-after-discovery", "post"),
        ("/api/v1/flows/{flow_id}", "put"),
    ] {
        let description = document["paths"][path][method]["description"]
            .as_str()
            .unwrap_or_default();
        assert!(!description.contains("Prefer horizontal"));
    }
    for name in [
        "CreateFlowRequest",
        "McpFlowCreateRequest",
        "UpdateFlowRequest",
    ] {
        let schema = &document["components"]["schemas"][name];
        let field = &schema["properties"]["mermaid_flowchart"];
        assert_eq!(field["oneOf"][0]["type"], "null");
        let reference = if name == "CreateFlowRequest" {
            &field["oneOf"][1]["allOf"][0]
        } else {
            &field["oneOf"][1]
        };
        assert_eq!(reference["$ref"], "#/components/schemas/MermaidFlowchart");
        assert!(field["oneOf"][1].get("description").is_none());
        let shared = &document["components"]["schemas"]["MermaidFlowchart"];
        let description = shared["description"]
            .as_str()
            .expect("MermaidFlowchart schema is missing its description");
        for expected in [
            "Prefer horizontal Mermaid flowcharts",
            "flowchart LR",
            "flowchart RL",
            "rather than TD/TB/BT",
        ] {
            assert!(description.contains(expected), "{name}: {expected}");
        }
        assert!(shared.get("pattern").is_none());
        assert!(shared.get("minLength").is_none());
        assert!(shared.get("maxLength").is_none());
        assert!(shared.get("enum").is_none());
        assert!(schema["required"]
            .as_array()
            .is_none_or(|required| !required.contains(&serde_json::json!("mermaid_flowchart"))));
    }
}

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
