use crate::modules::api::routes::openapi::openapi_document;

#[test]
fn validation_start_operations_retain_typed_success_responses() {
    let document = openapi_document();
    for (path, description) in [
        ("/api/v1/validations/start", "Started validation runs"),
        ("/api/v1/runs/start", "Started grouped runs"),
    ] {
        let response = &document["paths"][path]["post"]["responses"]["200"];
        assert_eq!(response["description"], description, "{path} response description");
        assert_eq!(
            response["content"]["application/json"]["schema"]["$ref"],
            "#/components/schemas/StartValidationRunsResponse",
            "{path} response schema"
        );
    }
}
