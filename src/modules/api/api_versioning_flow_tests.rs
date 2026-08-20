#[test]
fn flow_detail_openapi_contract_is_derived_from_utoipa() {
    let document = openapi_document();
    let detail = &document["paths"]["/api/v1/flows/{flow_id}"];
    let get = &detail["get"];
    let update = &detail["put"];

    assert!(documented_rest_operations().iter().all(
        |operation| !(operation.method == "get" && operation.path == "/api/v1/flows/{flow_id}")
    ));
    assert_eq!(get["operationId"], "get_flow");
    assert_eq!(get["tags"], serde_json::json!(["flows"]));
    assert_eq!(
        get["responses"]["200"]["content"]["application/json"]["schema"]["$ref"],
        "#/components/schemas/Flow"
    );
    assert_eq!(
        update["requestBody"]["content"]["application/json"]["schema"]["$ref"],
        "#/components/schemas/UpdateFlowRequest"
    );
    assert_eq!(
        update["responses"]["200"]["content"]["application/json"]["schema"]["$ref"],
        "#/components/schemas/Flow"
    );
    let request_schema = &document["components"]["schemas"]["UpdateFlowRequest"];
    assert_eq!(request_schema["type"], "object");
    assert_eq!(request_schema["required"], serde_json::Value::Null);
    assert_eq!(
        request_schema["properties"]["report_ids"]["type"],
        serde_json::json!(["array", "null"])
    );
    for field in ["name", "skill"] {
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

