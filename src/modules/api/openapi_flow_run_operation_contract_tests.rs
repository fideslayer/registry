use super::*;

#[test]
fn create_run_for_flow_openapi_operation_uses_creation_language() {
    let document = openapi_document();
    let operation = &document["paths"]["/api/v1/flows/{flow_id}/runs"]["post"];
    assert_eq!(operation["operationId"], "create_run_for_flow");
    assert!(document["paths"]["/api/v1/runs/{flow_id}/start"].is_null());
}
