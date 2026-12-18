use super::super::not_applicable::tests::{record, set_switch};
use crate::modules::api::service_tests::pr_validations_test_support::{fixture, link, SHA, SYSTEM_ID};
use reqwest::StatusCode;
use serde_json::Value;

const SHA_B: &str = "fedcba9876543210fedcba9876543210fedcba98";

/// Reads the GitHub Action verdict for one commit, as the verified pull request 7 Action.
async fn action_verdict(base: &str, sha: &str) -> (StatusCode, Value) {
    let url = format!("{base}/systems/{SYSTEM_ID}/pr-validations?sha={sha}");
    let response = reqwest::Client::new()
        .get(url)
        .header("authorization", "Bearer gha-main")
        .send()
        .await
        .unwrap();
    let status = response.status();
    (status, response.json::<Value>().await.unwrap_or(Value::Null))
}

#[tokio::test]
async fn recorded_commit_passes_the_action_read() {
    let (_state, base) = fixture().await;
    link(&base, SYSTEM_ID, "123", "owner/name").await;
    set_switch(&base, true).await;
    let (status, _) = record(&base, SYSTEM_ID, "Bearer allowed", SHA, "docs only").await;
    assert_eq!(status, StatusCode::OK);

    let (status, body) = action_verdict(&base, SHA).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["status"], "approved");
    assert_eq!(body["not_applicable_reason"], "docs only");
}

#[tokio::test]
async fn other_commit_has_no_run_and_still_fails() {
    let (_state, base) = fixture().await;
    link(&base, SYSTEM_ID, "123", "owner/name").await;
    set_switch(&base, true).await;
    record(&base, SYSTEM_ID, "Bearer allowed", SHA, "docs only").await;

    let (status, body) = action_verdict(&base, SHA_B).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert_eq!(body["reason"], "no_run");
}

#[tokio::test]
async fn switch_off_stops_the_pass() {
    let (_state, base) = fixture().await;
    link(&base, SYSTEM_ID, "123", "owner/name").await;
    set_switch(&base, true).await;
    record(&base, SYSTEM_ID, "Bearer allowed", SHA, "docs only").await;
    set_switch(&base, false).await;

    let (status, body) = action_verdict(&base, SHA).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert_eq!(body["reason"], "no_run");
}
