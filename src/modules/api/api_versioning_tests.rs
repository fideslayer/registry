use crate::modules::api::{
    routes::{
        openapi::{documented_rest_operations, openapi_document},
        router::allowed_request_headers,
    },
    service::parse_cors_allowed_origins_for_test,
};

#[test]
fn every_rest_operation_is_utoipa_derived() {
    assert!(documented_rest_operations().is_empty());
}

#[test]
fn flow_detail_openapi_contract_is_derived_from_utoipa() {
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
    let request_schema = &document["components"]["schemas"]["UpdateFlowRequest"];
    assert_eq!(request_schema["type"], "object");
    assert_eq!(
        request_schema["required"],
        serde_json::json!(["name", "skill"])
    );
    assert_eq!(request_schema["properties"]["name"]["type"], "string");
    assert_eq!(request_schema["properties"]["name"]["minLength"], 1);
    assert_eq!(request_schema["properties"]["skill"]["type"], "string");
    assert_eq!(request_schema["properties"]["skill"]["minLength"], 1);
}

#[test]
fn report_crud_openapi_contract_uses_typed_utoipa_schemas() {
    let document = openapi_document();
    let reports = &document["paths"]["/api/v1/reports"];
    let report = &document["paths"]["/api/v1/reports/{report_id}"];

    assert_eq!(
        reports["post"]["requestBody"]["content"]["application/json"]["schema"]["$ref"],
        "#/components/schemas/CreateReportRequest"
    );
    assert_eq!(
        reports["get"]["responses"]["200"]["content"]["application/json"]["schema"]["items"]
            ["$ref"],
        "#/components/schemas/Report"
    );
    for method in ["get", "put", "delete"] {
        assert_eq!(
            report[method]["responses"]["200"]["content"]["application/json"]["schema"]["$ref"],
            "#/components/schemas/Report",
            "{method} Report response"
        );
    }
    assert_eq!(
        document["components"]["schemas"]["CreateReportRequest"]["required"],
        serde_json::json!(["system_id", "name", "template"])
    );
}

#[test]
fn every_openapi_operation_has_non_empty_responses() {
    let document = openapi_document();
    for (path, item) in document["paths"].as_object().expect("OpenAPI paths") {
        for (method, operation) in item.as_object().expect("path item") {
            let responses = operation["responses"]
                .as_object()
                .expect("OpenAPI operation responses");
            assert!(
                !responses.is_empty(),
                "empty responses for {} {}",
                method.to_uppercase(),
                path
            );
            for (status, response) in responses {
                let description = response["description"].as_str().unwrap_or("");
                assert!(
                    !description.trim().is_empty(),
                    "blank response description for {} {} {}",
                    method.to_uppercase(),
                    path,
                    status
                );
            }
        }
    }
}

#[test]
fn mutating_openapi_operations_match_request_body_requirements() {
    let document = openapi_document();
    let required_body_operations = [
        ("POST", "/api/v1/flows"),
        ("POST", "/api/v1/client-auth/diagnostics"),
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
    let optional_body_operations = [("POST", "/api/v1/runs/{flow_id}/start")];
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

#[test]
fn checked_in_openapi_artifact_matches_the_generated_contract() {
    let artifact = std::fs::read_to_string("openapi.json")
        .expect("openapi.json should be generated and checked in");
    let checked_in: serde_json::Value =
        serde_json::from_str(&artifact).expect("openapi.json should contain valid JSON");

    assert_eq!(checked_in, openapi_document());
}

#[test]
fn swagger_openapi_covers_every_mounted_rest_operation() {
    let document = openapi_document();
    let paths = document
        .get("paths")
        .and_then(serde_json::Value::as_object)
        .expect("OpenAPI document should expose paths");

    for operation in documented_rest_operations() {
        assert!(
            paths.contains_key(&operation.path),
            "missing OpenAPI path {}",
            operation.path
        );
        let path = &paths[&operation.path];
        assert!(
            path.get(operation.method).is_some(),
            "missing OpenAPI operation {} {}",
            operation.method,
            operation.path
        );
    }
}

#[test]
fn client_auth_diagnostic_openapi_contract_is_strict_and_credential_free() {
    let document = openapi_document();
    let operation = &document["paths"]["/api/v1/client-auth/diagnostics"]["post"];
    let request_schema = &operation["requestBody"]["content"]["application/json"]["schema"];

    assert_eq!(
        request_schema["$ref"],
        "#/components/schemas/ClientAuthDiagnostic"
    );
    let diagnostic = &document["components"]["schemas"]["ClientAuthDiagnostic"];
    assert_eq!(diagnostic["additionalProperties"], false);
    assert!(diagnostic["properties"].get("accessToken").is_none());
    assert!(diagnostic["properties"].get("code").is_none());
    assert!(diagnostic["properties"].get("errorDescription").is_none());
    assert_eq!(
        operation["responses"]["204"]["description"],
        "Diagnostic accepted"
    );
    assert_eq!(
        operation["responses"]["413"]["description"],
        "Diagnostic body exceeds 1 KiB"
    );
}

#[test]
fn cors_allows_w3c_trace_context_from_browser_requests() {
    let headers = allowed_request_headers();

    assert!(headers.contains(&axum::http::HeaderName::from_static("traceparent")));
}

#[test]
fn cors_allowed_origins_rejects_wildcard_for_protected_api() {
    let error = parse_cors_allowed_origins_for_test(Some("https://app.fideslayer.com, *"))
        .expect_err("wildcard cors origin denied");

    assert!(error
        .to_string()
        .contains("API_CORS_ALLOWED_ORIGINS cannot include *"));
}
