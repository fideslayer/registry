//! "Not applicable" records of a System that links two GitHub repositories.
use super::super::not_applicable::tests::{call, set_switch, stored};
use crate::modules::api::service::AppState;
use crate::modules::api::service_tests::pr_validations_test_support::{
    fixture, link, SHA, SYSTEM_ID,
};
use reqwest::{Method, StatusCode};
use serde_json::{json, Value};
use std::sync::Arc;

/// Links repositories 123 and 456 and turns the workspace switch on.
async fn two_repositories() -> (Arc<AppState>, String) {
    let (state, base) = fixture().await;
    link(&base, SYSTEM_ID, "123", "owner/web").await;
    // The link endpoint keeps one link per System, so the second row is written directly.
    let second = "INSERT INTO system_github_repositories SELECT system_id, '456', 'owner/api', created_at FROM system_github_repositories";
    state
        .with_db(|db| Ok(db.execute(second, &[])?))
        .expect("second link");
    set_switch(&base, true).await;
    (state, base)
}

/// Records pull request 7 as not applicable, with an optional repository id.
async fn record(base: &str, repository_id: Option<&str>) -> (StatusCode, Value) {
    let url = format!("{base}/systems/{SYSTEM_ID}/pr-validations/not-applicable");
    let body = json!({"repository_id": repository_id, "pr_number": 7, "head_sha": SHA, "reason": "docs only"});
    call(Method::POST, url, "Bearer allowed", body).await
}

/// Reads the reason for pull request 7, with an optional repository id.
async fn read(base: &str, repository_id: Option<&str>) -> (StatusCode, Value) {
    let id = repository_id.map_or(String::new(), |id| format!("&repository_id={id}"));
    let url = format!(
        "{base}/systems/{SYSTEM_ID}/pr-validations/not-applicable?pr_number=7&sha={SHA}{id}"
    );
    call(Method::GET, url, "Bearer allowed", Value::Null).await
}

#[tokio::test]
async fn an_ambiguous_request_is_refused_and_stores_nothing() {
    let (state, base) = two_repositories().await;
    let (status, body) = record(&base, None).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert!(body.to_string().contains("repository_id is required"), "{body}");
    // No repository has a record, so the answer matches one linked repository without one: not found.
    assert_eq!(read(&base, None).await.0, StatusCode::NOT_FOUND);
    assert_eq!(stored(&state, SHA), Vec::<String>::new());
}

#[tokio::test]
async fn a_repository_that_is_not_linked_is_refused_and_stores_nothing() {
    let (state, base) = two_repositories().await;
    let (status, body) = record(&base, Some("999")).await;
    assert_eq!(status, StatusCode::CONFLICT);
    assert!(
        body.to_string().contains("the GitHub repository 999 is not linked"),
        "{body}"
    );
    assert_eq!(read(&base, Some("999")).await.0, StatusCode::NOT_FOUND);
    assert_eq!(stored(&state, SHA), Vec::<String>::new());
}

#[tokio::test]
async fn the_same_pull_request_number_in_the_other_repository_has_no_record() {
    let (_state, base) = two_repositories().await;
    let (status, body) = record(&base, Some("456")).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["repository"], "owner/api");
    assert_eq!(read(&base, Some("456")).await.0, StatusCode::OK);
    assert_eq!(read(&base, Some("123")).await.0, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn an_empty_or_non_numeric_repository_id_is_a_bad_request() {
    let (state, base) = two_repositories().await;
    for repository_id in ["", "12a", "0123"] {
        let (status, body) = record(&base, Some(repository_id)).await;
        assert_eq!(status, StatusCode::BAD_REQUEST, "{body}");
        assert!(body.to_string().contains("repository_id must be"), "{body}");
    }
    assert_eq!(stored(&state, SHA), Vec::<String>::new());
}

#[tokio::test]
async fn a_system_without_a_repository_says_so() {
    let (_state, base) = fixture().await;
    set_switch(&base, true).await;
    let (status, body) = record(&base, None).await;
    assert_eq!(status, StatusCode::CONFLICT);
    assert!(body.to_string().contains("no linked GitHub repository"), "{body}");
}
