use crate::modules::api::routes::openapi::openapi_document;

#[test]
fn run_suite_start_operations_retain_typed_success_responses() {
    let document = openapi_document();
    let response = &document["paths"]["/api/v1/run-suites/start"]["post"]["responses"]["200"];
    assert_eq!(response["description"], "Started Run Suite runs");
    assert_eq!(
        response["content"]["application/json"]["schema"]["$ref"],
        "#/components/schemas/StartRunSuiteResponse"
    );
}
