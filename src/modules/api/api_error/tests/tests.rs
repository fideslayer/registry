use axum::response::IntoResponse;
use serde_json::Value;

use super::ApiError;

#[path = "fault_tests.rs"]
mod fault_tests;
#[path = "log_tests.rs"]
mod log_tests;
#[path = "db_response_tests.rs"]
mod db_response_tests;

/// Reads the status and the JSON body of an error answer.
async fn answer(error: ApiError) -> (u16, Value) {
    let response = error.into_response();
    let status = response.status().as_u16();
    let bytes = axum::body::to_bytes(response.into_body(), usize::MAX)
        .await
        .expect("body");
    (status, serde_json::from_slice(&bytes).expect("json"))
}

#[tokio::test]
async fn a_server_fault_shows_no_internal_detail() {
    let (status, body) = answer(ApiError::Configuration("SECRET_KEY is required".to_string())).await;
    assert_eq!(status, 500);
    assert_eq!(body["code"], "configuration_error");
    assert!(!body["error"].as_str().expect("error").contains("SECRET_KEY"));
    assert_eq!(body["trace_id"].as_str().expect("trace_id").len(), 32);
}

#[tokio::test]
async fn each_refused_sign_in_has_its_own_code() {
    for (error, code) in [
        (ApiError::CredentialMissing, "credential_missing"),
        (ApiError::CredentialScheme, "credential_scheme_unsupported"),
        (ApiError::Unauthorized, "credential_rejected"),
        (ApiError::ServiceKeyRejected, "sign_in_unavailable"),
    ] {
        let (status, body) = answer(error).await;
        assert_eq!((status, body["code"].as_str()), (401, Some(code)));
    }
}

#[tokio::test]
async fn text_that_clients_match_stays() {
    let budget = ApiError::BadRequest("flow_instructions_budget: 21/20".to_string());
    let (_, body) = answer(budget).await;
    assert_eq!(body["error"], "bad request: flow_instructions_budget: 21/20");
    assert_eq!(body["code"], "flow_instructions_budget");
    let fonts = ApiError::FlowPreviewUnavailable("Flow preview fonts are unavailable");
    let (status, body) = answer(fonts).await;
    assert_eq!(status, 500);
    assert_eq!(body["error"], "Flow preview fonts are unavailable");
}

#[test]
fn every_error_answer_is_declared_in_the_contract() {
    let document = crate::modules::api::routes::openapi::openapi_document();
    let reference = "#/components/schemas/ErrorResponse";
    for (path, operations) in document["paths"].as_object().expect("paths") {
        for operation in operations.as_object().expect("path item").values() {
            let Some(responses) = operation["responses"].as_object() else {
                continue;
            };
            for (status, response) in responses {
                if status == "default" || status.starts_with(['4', '5']) {
                    let schema = &response["content"]["application/json"]["schema"];
                    assert_eq!(schema["$ref"], reference, "{path} {status}");
                }
            }
        }
    }
    assert!(document["components"]["schemas"]["ErrorCode"]["enum"].is_array());
}
