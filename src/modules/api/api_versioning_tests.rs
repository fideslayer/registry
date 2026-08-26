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

include!("api_versioning_flow_tests.rs");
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
fn explicit_flow_and_report_version_actions_are_in_the_openapi_contract() {
    let document = openapi_document();
    for path in [
        "/api/v1/flows/{flow_id}/versions",
        "/api/v1/reports/{report_id}/versions",
    ] {
        assert!(
            document["paths"][path]["get"].is_object(),
            "missing GET {path}"
        );
        assert!(
            document["paths"][path]["post"].is_object(),
            "missing POST {path}"
        );
        assert_eq!(
            document["paths"][path]["post"]["responses"]["200"]["content"]["application/json"]
                ["schema"]["$ref"],
            "#/components/schemas/EntityVersion"
        );
    }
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

include!("openapi_contract_tests.rs");
