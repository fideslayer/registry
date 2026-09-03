use crate::modules::api::routes::openapi::openapi_document;

#[test]
fn lifecycle_execution_openapi_documents_remote_execution() {
    let document = openapi_document();
    let responses = &document["paths"]["/api/v1/runs/{run_id}/execute"]["post"]["responses"];

    assert_eq!(
        responses["200"]["description"],
        "Recorded local-agent handoff or started managed remote execution"
    );
    assert_eq!(
        responses["400"]["description"],
        "Run is not ready or execution configuration is invalid"
    );
}
