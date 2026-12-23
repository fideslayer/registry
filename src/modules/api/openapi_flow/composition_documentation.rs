use super::*;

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
