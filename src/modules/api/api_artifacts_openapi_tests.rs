use crate::modules::api::routes::openapi::openapi_document;

#[test]
fn artifact_openapi_preserves_success_and_missing_response_statuses() {
    let document = openapi_document();
    let responses = &document["paths"]["/artifacts/{path}"]["get"]["responses"];

    assert!(responses["200"].is_object());
    assert!(responses["404"].is_object());
}
