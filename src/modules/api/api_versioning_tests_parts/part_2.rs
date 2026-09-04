#[test]
fn mutating_openapi_operations_match_request_body_requirements() {
    let document = openapi_document();
    let required_body_operations = [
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
        ("POST", "/api/v1/validations"),
        ("POST", "/api/v1/validations/start"),
        ("POST", "/api/v1/release-checks"),
        ("POST", "/api/v1/runs/start"),
        ("POST", "/api/v1/workspaces"),
        ("PATCH", "/api/v1/workspaces/{workspace_id}"),
        ("POST", "/api/v1/workspaces/{workspace_id}/memberships"),
        (
            "PATCH",
            "/api/v1/workspaces/{workspace_id}/memberships/{user_id}",
        ),
        ("POST", "/mcp"),
    ];
    let optional_body_operations = [("POST", "/api/v1/flows/{flow_id}/runs")];
    let no_body_operations = [
        ("POST", "/api/v1/runs/{run_id}/archive"),
        ("POST", "/api/v1/runs/{run_id}/unarchive"),
        ("POST", "/api/v1/workspaces/{workspace_id}/archive"),
    ];

    for (method, path) in required_body_operations {
        let operation = &document["paths"][path][method.to_lowercase()];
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

    let mcp_response = &document["paths"]["/mcp"]["post"]["responses"]["200"];
    assert_eq!(mcp_response["description"], "MCP JSON-RPC response");
    assert!(mcp_response["content"].is_object(), "missing MCP 200 response body");

    for (method, path) in optional_body_operations {
        let operation = &document["paths"][path][method.to_lowercase()];
        let request_body = &operation["requestBody"];
        assert!(
            request_body.is_object(),
            "missing request body for {method} {path}"
        );
        assert!(
            request_body["required"].is_null()
                || request_body["required"] == serde_json::json!(false),
            "request body should be optional for {method} {path}"
        );
    }

    for (method, path) in no_body_operations {
        let operation = &document["paths"][path][method.to_lowercase()];
        assert!(operation.is_object(), "missing operation {method} {path}");
        assert!(
            operation.get("requestBody").is_none(),
            "unexpected request body for {method} {path}"
        );
    }
}

include!("../openapi_contract_tests.rs");
