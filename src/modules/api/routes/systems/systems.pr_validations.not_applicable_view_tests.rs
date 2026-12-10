use super::super::not_applicable::tests::{record, set_switch};
use crate::modules::api::service_tests::pr_validations_test_support::{
    fixture, link, SHA, SYSTEM_ID,
};
use reqwest::StatusCode;
use serde_json::Value;

const SHA_B: &str = "fedcba9876543210fedcba9876543210fedcba98";

/// Reads the recorded reason for one commit of pull request 7, with the bearer header value.
async fn read(base: &str, auth: &str, sha: &str) -> (StatusCode, Value) {
    let url = format!("{base}/systems/{SYSTEM_ID}/pr-validations/not-applicable?pr_number=7&sha={sha}");
    let response = reqwest::Client::new()
        .get(url)
        .header("authorization", auth)
        .send()
        .await
        .unwrap();
    let status = response.status();
    (status, response.json::<Value>().await.unwrap_or(Value::Null))
}

#[tokio::test]
async fn signed_in_user_reads_the_recorded_reason() {
    let (_state, base) = fixture().await;
    link(&base, SYSTEM_ID, "123", "owner/name").await;
    set_switch(&base, true).await;
    let (status, _) = record(&base, SYSTEM_ID, "Bearer allowed", SHA, "docs only").await;
    assert_eq!(status, StatusCode::OK);

    let (status, body) = read(&base, "Bearer allowed", SHA).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["reason"], "docs only");
    assert_eq!(body["head_sha"], SHA);
    assert_eq!(body["pr_number"], 7);
}

#[tokio::test]
async fn other_commit_has_no_record() {
    let (_state, base) = fixture().await;
    link(&base, SYSTEM_ID, "123", "owner/name").await;
    set_switch(&base, true).await;
    record(&base, SYSTEM_ID, "Bearer allowed", SHA, "docs only").await;

    let (status, _) = read(&base, "Bearer allowed", SHA_B).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn switch_off_hides_the_reason() {
    let (_state, base) = fixture().await;
    link(&base, SYSTEM_ID, "123", "owner/name").await;
    set_switch(&base, true).await;
    record(&base, SYSTEM_ID, "Bearer allowed", SHA, "docs only").await;
    set_switch(&base, false).await;

    let (status, _) = read(&base, "Bearer allowed", SHA).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn malformed_sha_is_rejected() {
    let (_state, base) = fixture().await;
    link(&base, SYSTEM_ID, "123", "owner/name").await;

    let (status, _) = read(&base, "Bearer allowed", "ABC").await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
}
