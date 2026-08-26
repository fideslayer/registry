#[test]
fn create_run_for_flow_openapi_operation_uses_creation_language() {
    let document = openapi_document();
    let operation = &document["paths"]["/api/v1/flows/{flow_id}/runs"]["post"];

    assert_eq!(operation["operationId"], "create_run_for_flow");
    assert!(document["paths"]["/api/v1/runs/{flow_id}/start"].is_null());
}

#[test]
fn flow_openapi_publishes_a_client_usable_response_contract() {
    let document = openapi_document();
    let flow_schema = &document["components"]["schemas"]["Flow"];
    let required = flow_schema["required"]
        .as_array()
        .expect("Flow schema required properties");
    let list_items = &document["paths"]["/api/v1/flows"]["get"]["responses"]["200"]
        ["content"]["application/json"]["schema"]["items"];

    assert!(
        required.iter().any(|value| value == "skill"),
        "Flow responses always serialize skill, so the OpenAPI contract must require it"
    );
    assert_eq!(list_items["$ref"], "#/components/schemas/Flow");
}

#[test]
fn flow_openapi_documents_environment_and_composition_contracts() {
    let document = openapi_document();
    let create_operation = &document["paths"]["/api/v1/flows"]["post"];
    let update_operation = &document["paths"]["/api/v1/flows/{flow_id}"]["put"];
    let create_skill =
        &document["components"]["schemas"]["CreateFlowRequest"]["properties"]["skill"];
    let update_skill =
        &document["components"]["schemas"]["UpdateFlowRequest"]["properties"]["skill"];

    assert!(create_operation["summary"]
        .as_str()
        .expect("create-flow summary")
        .contains("composite Flow"));
    assert!(create_operation["description"]
        .as_str()
        .expect("create-flow description")
        .contains("calls the Flow named"));
    assert!(create_operation["description"]
        .as_str()
        .expect("create-flow description")
        .contains("`registry__list_flows`"));
    assert!(create_operation["description"]
        .as_str()
        .expect("create-flow description")
        .contains("rather than replacing it with generic prose"));
    assert!(update_operation["description"]
        .as_str()
        .expect("update-flow description")
        .contains("`/flow-name` string"));
    assert!(update_operation["description"]
        .as_str()
        .expect("update-flow description")
        .contains("`registry__list_flows`"));
    for skill in [create_skill, update_skill] {
        assert!(skill["description"]
            .as_str()
            .expect("flow skill description")
            .contains("Flow-composition token"));
        assert!(skill["description"]
            .as_str()
            .expect("flow skill description")
            .contains("/login-email-otp"));
    }
    assert!(create_skill["description"]
        .as_str()
        .expect("create-flow skill description")
        .contains("Do not include target URLs"));
}

#[test]
fn flow_discovery_routes_use_the_registry_contract() {
    let document = openapi_document();
    assert!(document["paths"]["/api/v1/flows"]["get"].is_object());
    assert!(document["paths"]["/api/v1/flows/create-after-discovery"]["post"].is_object());
    assert!(document["paths"]["/api/v1/mcp/flows/discover"].is_null());
    assert!(document["paths"]["/api/v1/mcp/flows/create"].is_null());
    assert!(document["components"]["schemas"]["McpFlowDiscoveryRequest"].is_null());
    assert!(document["components"]["schemas"]["McpFlowDiscoveryResponse"].is_null());
}

#[test]
fn checked_in_openapi_artifact_matches_the_generated_contract() {
    let artifact = std::fs::read_to_string("openapi.json")
        .expect("openapi.json should be generated and checked in");
    let checked_in: serde_json::Value =
        serde_json::from_str(&artifact).expect("openapi.json should contain valid JSON");

    assert_eq!(checked_in, openapi_document());
}

#[test]
fn swagger_openapi_covers_every_mounted_rest_operation() {
    let document = openapi_document();
    let paths = document
        .get("paths")
        .and_then(serde_json::Value::as_object)
        .expect("OpenAPI document should expose paths");

    for operation in documented_rest_operations() {
        assert!(
            paths.contains_key(&operation.path),
            "missing OpenAPI path {}",
            operation.path
        );
        let path = &paths[&operation.path];
        assert!(
            path.get(operation.method).is_some(),
            "missing OpenAPI operation {} {}",
            operation.method,
            operation.path
        );
    }
}

#[test]
fn cors_allows_w3c_trace_context_from_browser_requests() {
    let headers = allowed_request_headers();

    assert!(headers.contains(&axum::http::HeaderName::from_static("traceparent")));
}

#[test]
fn cors_allowed_origins_rejects_wildcard_for_protected_api() {
    let error = parse_cors_allowed_origins_for_test(Some("https://app.fideslayer.com, *"))
        .expect_err("wildcard cors origin denied");

    assert!(error
        .to_string()
        .contains("API_CORS_ALLOWED_ORIGINS cannot include *"));
}
