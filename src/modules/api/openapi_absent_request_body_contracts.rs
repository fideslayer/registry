use crate::modules::api::routes::openapi::openapi_document;

#[test]
fn archival_openapi_operations_do_not_declare_request_bodies() {
    let document = openapi_document();
    for path in [
        "/api/v1/runs/{run_id}/archive",
        "/api/v1/runs/{run_id}/unarchive",
        "/api/v1/workspaces/{workspace_id}/archive",
    ] {
        let operation = &document["paths"][path]["post"];
        assert!(operation.is_object(), "missing operation POST {path}");
        assert!(
            operation.get("requestBody").is_none(),
            "unexpected request body for POST {path}"
        );
    }
}
