use crate::modules::api::service::AppState;
use crate::modules::api::service_tests::pr_validations_test_support::{
    fixture, link, SHA, SYSTEM_ID,
};
use reqwest::{Method, StatusCode};
use serde_json::{json, Value};

const SHA_B: &str = "fedcba9876543210fedcba9876543210fedcba98";

/// Sends one request with the bearer header value and returns the status and JSON body.
pub(crate) async fn call(method: Method, url: String, auth: &str, body: Value) -> (StatusCode, Value) {
    let client = reqwest::Client::new();
    let request = client.request(method, url).header("authorization", auth).json(&body);
    let response = request.send().await.unwrap();
    let status = response.status();
    (status, response.json().await.unwrap_or(Value::Null))
}

/// Turns the workspace switch on or off as its owner.
pub(crate) async fn set_switch(base: &str, on: bool) {
    let url = format!("{base}/workspaces/workspace-main/settings/not-applicable");
    let body = json!({ "allow_not_applicable_validation": on });
    let (status, _) = call(Method::PUT, url, "Bearer owner-token", body).await;
    assert_eq!(status, StatusCode::OK);
}

/// Records "not applicable" for a System with the bearer header value and commit.
pub(crate) async fn record(base: &str, system: &str, auth: &str, sha: &str, reason: &str) -> (StatusCode, Value) {
    let url = format!("{base}/systems/{system}/pr-validations/not-applicable");
    let body = json!({ "pr_number": 7, "head_sha": sha, "reason": reason });
    call(Method::POST, url, auth, body).await
}

/// Reads the stored reasons for one commit.
pub(crate) fn stored(state: &AppState, sha: &str) -> Vec<String> {
    let query = "SELECT reason FROM pr_not_applicable_records WHERE head_sha = $1";
    let reasons = state.with_db(|db| {
        let rows = db.query(query, &[&sha])?;
        Ok(rows.iter().map(|row| row.get::<_, String>(0)).collect())
    });
    reasons.unwrap()
}

#[tokio::test]
async fn switch_off_refuses_the_record() {
    let (state, base) = fixture().await;
    link(&base, SYSTEM_ID, "123", "owner/name").await;
    set_switch(&base, false).await;

    let (status, body) = record(&base, SYSTEM_ID, "Bearer allowed", SHA, "no flow").await;
    assert_eq!(status, StatusCode::CONFLICT, "{body}");
    assert_eq!(stored(&state, SHA), Vec::<String>::new());
}

#[tokio::test]
async fn switch_on_records_one_decision_per_commit() {
    let (state, base) = fixture().await;
    link(&base, SYSTEM_ID, "123", "owner/name").await;
    set_switch(&base, true).await;

    let (status, body) = record(&base, SYSTEM_ID, "Bearer allowed", SHA, " docs only ").await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["reason"], "docs only");
    assert_eq!(body["recorded_by"], "auth0|editor");
    assert_eq!(body["check_updated"], false);
    record(&base, SYSTEM_ID, "Bearer allowed", SHA_B, "other commit").await;
    assert_eq!(stored(&state, SHA), ["docs only"]);
    assert_eq!(stored(&state, SHA_B), ["other commit"]);
    // Recording again for the same commit replaces the reason.
    record(&base, SYSTEM_ID, "Bearer allowed", SHA, "new reason").await;
    assert_eq!(stored(&state, SHA), ["new reason"]);
}
