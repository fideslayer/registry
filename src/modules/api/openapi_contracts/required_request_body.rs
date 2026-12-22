use crate::modules::api::routes::openapi::openapi_document;

const REQUIRED_BODY_OPERATIONS: &[(&str, &str)] = &[
    ("POST", "/api/v1/client-telemetry"),
    ("POST", "/api/v1/flows"),
    ("POST", "/api/v1/reports"),
    ("POST", "/api/v1/runs"),
    ("PUT", "/api/v1/runs/{run_id}"),
    ("POST", "/api/v1/runs/{run_id}/execute"),
    ("POST", "/api/v1/runs/{run_id}/review"),
    ("POST", "/api/v1/runs/{run_id}/stop"),
    ("PUT", "/api/v1/settings/environments"),
    ("POST", "/api/v1/systems"),
    ("PUT", "/api/v1/systems/{system_id}"),
    ("PUT", "/api/v1/systems/{system_id}/members/{user_id}"),
    ("PUT", "/api/v1/token-attribute-profile"),
    ("POST", "/api/v1/run-suites"),
    ("POST", "/api/v1/run-suites/start"),
    ("POST", "/api/v1/workspaces"),
    ("PATCH", "/api/v1/workspaces/{workspace_id}"),
    ("POST", "/api/v1/workspaces/{workspace_id}/memberships"),
    (
        "PATCH",
        "/api/v1/workspaces/{workspace_id}/memberships/{user_id}",
    ),
    ("POST", "/mcp"),
];

#[test]
fn mutating_openapi_operations_require_declared_request_bodies() {
    let document = openapi_document();
    for (method, path) in REQUIRED_BODY_OPERATIONS {
        let operation = &document["paths"][*path][method.to_lowercase()];
        assert!(operation.is_object(), "missing operation {method} {path}");
        let request_body = &operation["requestBody"];
        assert!(
            request_body.is_object(),
            "missing request body for {method} {path}"
        );
        assert_ne!(
            request_body["required"],
            serde_json::json!(false),
            "request body should be required for {method} {path}"
        );
    }
}
