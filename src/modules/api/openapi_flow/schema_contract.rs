use super::*;

#[test]
fn flow_openapi_publishes_a_client_usable_response_contract() {
    let document = openapi_document();
    let flow_schema = &document["components"]["schemas"]["Flow"];
    let required = flow_schema["required"]
        .as_array()
        .expect("Flow schema required properties");
    let list_items = &document["paths"]["/api/v1/flows"]["get"]["responses"]["200"]["content"]
        ["application/json"]["schema"]["items"];
    assert!(
        required.iter().any(|value| value == "instructions"),
        "Flow responses always serialize instructions, so the OpenAPI contract must require it"
    );
    assert_eq!(list_items["$ref"], "#/components/schemas/Flow");
}
