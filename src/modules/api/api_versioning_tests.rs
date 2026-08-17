use std::collections::BTreeSet;

use crate::modules::api::{
    routes::{
        openapi::{documented_rest_operations, openapi_document},
        router::allowed_request_headers,
    },
    service::parse_cors_allowed_origins_for_test,
};

fn legacy_generic_json_mutations() -> BTreeSet<String> {
    BTreeSet::from([
        "POST /api/v1/flows".to_string(),
        "POST /api/v1/runs".to_string(),
        "POST /api/v1/runs/start".to_string(),
        "POST /api/v1/runs/{flow_id}/start".to_string(),
        "PUT /api/v1/runs/{run_id}".to_string(),
        "POST /api/v1/runs/{run_id}/archive".to_string(),
        "POST /api/v1/runs/{run_id}/execute".to_string(),
        "POST /api/v1/runs/{run_id}/review".to_string(),
        "POST /api/v1/runs/{run_id}/stop".to_string(),
        "POST /api/v1/runs/{run_id}/unarchive".to_string(),
        "POST /api/v1/schedules".to_string(),
        "POST /api/v1/schedules/{schedule_id}/pause".to_string(),
        "POST /api/v1/schedules/{schedule_id}/resume".to_string(),
        "PUT /api/v1/settings/environments".to_string(),
        "POST /api/v1/systems".to_string(),
        "PUT /api/v1/systems/{system_id}".to_string(),
        "PUT /api/v1/systems/{system_id}/members/{user_id}".to_string(),
        "POST /api/v1/systems/{system_id}/schedules".to_string(),
        "PUT /api/v1/token-attribute-profile".to_string(),
        "POST /api/v1/validations".to_string(),
        "POST /api/v1/validations/start".to_string(),
        "POST /api/v1/workspaces".to_string(),
        "PATCH /api/v1/workspaces/{workspace_id}".to_string(),
        "POST /api/v1/workspaces/{workspace_id}/archive".to_string(),
        "POST /mcp".to_string(),
    ])
}

#[test]
fn every_rest_operation_is_utoipa_derived() {
    assert!(documented_rest_operations().is_empty());
}

#[test]
fn api_exposes_only_v1_product_routes() {
    let paths = documented_rest_operations()
        .into_iter()
        .map(|operation| operation.path)
        .filter(|path| path.starts_with("/api"))
        .collect::<Vec<_>>();

    assert!(!paths.is_empty());
    assert!(paths.iter().all(|path| path.starts_with("/api/v1/")));
}

#[test]
fn api_exposes_workspace_listing_under_the_v1_prefix() {
    let paths = documented_rest_operations()
        .into_iter()
        .filter(|operation| operation.method == "get" && operation.path.ends_with("/workspaces"))
        .map(|operation| operation.path)
        .collect::<Vec<_>>();

    assert_eq!(paths, ["/api/v1/workspaces"]);
}

#[test]
fn run_crud_operations_are_documented() {
    let operations = documented_rest_operations();
    let run_operations = operations
        .into_iter()
        .filter(|operation| operation.path == "/api/v1/runs/{run_id}")
        .map(|operation| operation.method)
        .collect::<Vec<_>>();

    assert_eq!(run_operations, ["get", "put", "delete"]);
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
fn new_mutating_openapi_operations_must_not_use_generic_json() {
    let document = openapi_document();
    let generic_operations = document["paths"]
        .as_object()
        .expect("OpenAPI paths")
        .iter()
        .flat_map(|(path, item)| {
            item.as_object().into_iter().flat_map(move |operations| {
                operations.iter().filter_map(move |(method, operation)| {
                    let schema = &operation["requestBody"]["content"]["application/json"]["schema"];
                    (schema["$ref"] == "#/components/schemas/JsonObject")
                        .then(|| format!("{} {path}", method.to_uppercase()))
                })
            })
        })
        .collect::<BTreeSet<_>>();

    assert_eq!(generic_operations, legacy_generic_json_mutations());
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
