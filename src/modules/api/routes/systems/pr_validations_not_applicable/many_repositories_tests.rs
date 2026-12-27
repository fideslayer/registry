//! "Not applicable" records of a System that links 21 GitHub repositories, read without `repository_id`.
use super::super::not_applicable::tests::{call, set_switch};
use crate::modules::api::service::AppState;
use crate::modules::api::service_tests::pr_validations_test_support::{fixture, SHA, SYSTEM_ID};
use reqwest::{Method, StatusCode};
use serde_json::{json, Value};
use std::sync::Arc;

/// Links 21 repositories with the ids 9001 to 9021 and turns the workspace switch on.
async fn many_repositories() -> (Arc<AppState>, String) {
    let (state, base) = fixture().await;
    let link = format!("INSERT INTO system_github_repositories (system_id, github_repository_id, repository, created_at) SELECT '{SYSTEM_ID}', (9000 + n)::text, 'owner/repository-' || n, 'now' FROM generate_series(1, 21) AS n");
    state
        .with_db(|db| Ok(db.batch_execute(&link)?))
        .expect("links");
    set_switch(&base, true).await;
    (state, base)
}

/// Records one pull request as not applicable, with an optional repository id.
async fn record(base: &str, repository_id: Option<&str>, pr_number: u64) -> (StatusCode, Value) {
    let url = format!("{base}/systems/{SYSTEM_ID}/pr-validations/not-applicable");
    let body = json!({"repository_id": repository_id, "pr_number": pr_number, "head_sha": SHA, "reason": "docs only"});
    call(Method::POST, url, "Bearer allowed", body).await
}

/// Reads the reason for one pull request, with an optional repository id.
async fn read(base: &str, pr_number: u64, repository_id: Option<&str>) -> (StatusCode, Value) {
    let id = repository_id.map_or(String::new(), |id| format!("&repository_id={id}"));
    let url = format!(
        "{base}/systems/{SYSTEM_ID}/pr-validations/not-applicable?pr_number={pr_number}&sha={SHA}{id}"
    );
    call(Method::GET, url, "Bearer allowed", Value::Null).await
}

#[tokio::test]
async fn one_record_among_many_repositories_answers_without_repository_id() {
    let (_state, base) = many_repositories().await;
    let (status, body) = record(&base, Some("9001"), 7).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let (status, body) = read(&base, 7, None).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["reason"], "docs only");
}

#[tokio::test]
async fn records_in_two_repositories_still_need_the_repository_id() {
    let (_state, base) = many_repositories().await;
    assert_eq!(record(&base, Some("9001"), 7).await.0, StatusCode::OK);
    assert_eq!(record(&base, Some("9002"), 7).await.0, StatusCode::OK);
    let (status, body) = read(&base, 7, None).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{body}");
    assert!(
        body.to_string().contains("has a not-applicable record that passes this commit"),
        "{body}"
    );
}

#[tokio::test]
async fn a_record_of_another_pull_request_does_not_count() {
    let (_state, base) = many_repositories().await;
    assert_eq!(record(&base, Some("9001"), 7).await.0, StatusCode::OK);
    assert_eq!(record(&base, Some("9002"), 8).await.0, StatusCode::OK);
    let (status, body) = read(&base, 7, None).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["reason"], "docs only");
}

#[tokio::test]
async fn a_switched_off_workspace_shows_no_reason() {
    let (_state, base) = many_repositories().await;
    assert_eq!(record(&base, Some("9001"), 7).await.0, StatusCode::OK);
    set_switch(&base, false).await;
    let (status, body) = read(&base, 7, None).await;
    assert_eq!(status, StatusCode::NOT_FOUND, "{body}");
    assert!(!body.to_string().contains("docs only"), "{body}");
}
