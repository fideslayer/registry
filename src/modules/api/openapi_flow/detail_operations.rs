use crate::modules::api::routes::openapi::{documented_rest_operations, openapi_document};

#[test]
fn flow_detail_openapi_operations_are_utoipa_derived() {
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
}
