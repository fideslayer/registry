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

include!("../api_versioning_flow_tests.rs");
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
