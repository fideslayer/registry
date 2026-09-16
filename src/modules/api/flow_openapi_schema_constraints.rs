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
            .unwrap();
        for expected in [
            "Prefer horizontal Mermaid flowcharts",
            "flowchart LR",
            "flowchart RL",
            "rather than TD/TB/BT",
        ] {
            assert!(description.contains(expected), "{path}: {expected}");
        }
    }
    for name in [
        "CreateFlowRequest",
        "McpFlowCreateRequest",
        "UpdateFlowRequest",
    ] {
        let schema = &document["components"]["schemas"][name];
        let field = &schema["properties"]["mermaid_flowchart"];
        let description = field["description"].as_str().unwrap();
        for expected in [
            "Prefer horizontal Mermaid flowcharts",
            "flowchart LR",
            "flowchart RL",
            "rather than TD/TB/BT",
        ] {
            assert!(description.contains(expected), "{name}: {expected}");
        }
        assert!(field.get("pattern").is_none());
        assert!(field.get("enum").is_none());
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
    for schema_name in ["Flow", "CreateFlowRequest", "UpdateFlowRequest"] {
        let schema = &document["components"]["schemas"][schema_name];
        let type_schema = &schema["properties"]["mermaid_flowchart"]["type"];
        assert!(type_schema == "string" || type_schema.as_array().is_some());
        if schema_name != "UpdateFlowRequest" {
            assert_eq!(schema["properties"]["mermaid_flowchart"]["minLength"], 1);
            assert_eq!(
                schema["properties"]["mermaid_flowchart"]["maxLength"],
                20480
            );
        }
        assert!(schema["required"]
            .as_array()
            .is_none_or(|required| !required.contains(&serde_json::json!("mermaid_flowchart"))));
    }
}
