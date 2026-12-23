use crate::modules::api::routes::openapi::openapi_document;

#[test]
fn artifact_openapi_preserves_success_and_missing_response_statuses() {
    let document = openapi_document();
    let responses = &document["paths"]["/artifacts/{path}"]["get"]["responses"];

    assert!(responses["200"].is_object());
    assert!(responses["404"].is_object());
}

#[test]
fn signed_artifact_links_are_published_in_openapi() {
    let document = openapi_document();
    assert!(
        document["paths"]["/api/v1/workspaces/{workspace_id}/artifacts/{artifact}/signed-url"]
            ["post"]
            .is_object()
    );
    assert!(
        document["paths"]["/api/v1/workspaces/{workspace_id}/artifacts/{artifact}"]["get"]
            .is_object()
    );
    assert!(document["components"]["schemas"]["SignedArtifactUrl"].is_object());
}
