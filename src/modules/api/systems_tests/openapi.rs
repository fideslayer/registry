use crate::modules::api::routes::openapi::openapi_document;

#[test]
fn system_openapi_preserves_mutation_and_missing_response_statuses() {
    let document = openapi_document();
    let system = &document["paths"]["/api/v1/systems/{system_id}"];

    assert!(system["get"]["responses"]["404"].is_object());
    assert!(system["put"]["responses"]["200"].is_object());
    assert!(system["put"]["responses"]["404"].is_object());
    assert!(system["delete"]["responses"]["204"].is_object());
    assert!(system["delete"]["responses"]["404"].is_object());
}
