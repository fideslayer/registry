use crate::modules::api::routes::openapi::openapi_document;

#[test]
fn create_run_for_flow_openapi_request_body_is_optional() {
    let document = openapi_document();
    let operation = &document["paths"]["/api/v1/flows/{flow_id}/runs"]["post"];
    let request_body = &operation["requestBody"];
    assert!(
        request_body.is_object(),
        "missing request body for POST /api/v1/flows/{{flow_id}}/runs"
    );
    assert!(
        request_body["required"].is_null() || request_body["required"] == serde_json::json!(false),
        "request body should be optional for POST /api/v1/flows/{{flow_id}}/runs"
    );
}
