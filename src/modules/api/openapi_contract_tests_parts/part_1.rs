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
        required.iter().any(|value| value == "instructions"),
        "Flow responses always serialize instructions, so the OpenAPI contract must require it"
    );
    assert_eq!(list_items["$ref"], "#/components/schemas/Flow");
}

#[test]
fn flow_openapi_documents_environment_and_composition_contracts() {
    let document = openapi_document();
    let create_operation = &document["paths"]["/api/v1/flows"]["post"];
    let update_operation = &document["paths"]["/api/v1/flows/{flow_id}"]["put"];
    let create_instructions =
        &document["components"]["schemas"]["CreateFlowRequest"]["properties"]["instructions"];
    let update_instructions =
        &document["components"]["schemas"]["UpdateFlowRequest"]["properties"]["instructions"];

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
    for instructions in [create_instructions, update_instructions] {
        assert!(instructions["description"]
            .as_str()
            .expect("flow instructions description")
            .contains("Flow-composition token"));
        assert!(instructions["description"]
            .as_str()
            .expect("flow instructions description")
            .contains("/login-email-otp"));
    }
    assert!(create_instructions["description"]
        .as_str()
        .expect("create-flow instructions description")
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
