use super::pr_validations_test_support::{fixture, get, link, SHA, SYSTEM_ID};
use reqwest::StatusCode;
use serde_json::json;

#[tokio::test(flavor = "multi_thread")]
async fn rejects_malformed_commit_or_system() {
    let (_state, base) = fixture().await;
    let bad = [
        "",
        "?sha=",
        "?sha=0123",
        "?sha=0123456789ABCDEF0123456789ABCDEF01234567",
    ];
    for query in bad {
        let (status, _) = get(&base, SYSTEM_ID, "gha-main", query).await;
        assert_eq!(status, StatusCode::BAD_REQUEST, "query {query:?}");
    }
    let (status, _) = get(&base, "not-a-uuid", "gha-main", &format!("?sha={SHA}")).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
}

#[tokio::test(flavor = "multi_thread")]
async fn rejects_token_that_auth_service_does_not_verify() {
    let (_state, base) = fixture().await;
    let (status, _) = get(&base, SYSTEM_ID, "gha-denied", &format!("?sha={SHA}")).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
}

#[tokio::test(flavor = "multi_thread")]
async fn user_without_system_access_is_forbidden() {
    let (_state, base) = fixture().await;
    link(&base, SYSTEM_ID, "123", "owner/name").await;
    let (status, _) = get(&base, SYSTEM_ID, "denied-user", &format!("?sha={SHA}")).await;
    assert_eq!(status, StatusCode::FORBIDDEN);
}

#[tokio::test(flavor = "multi_thread")]
async fn user_with_system_access_reads_the_linked_repository() {
    let (_state, base) = fixture().await;
    link(&base, SYSTEM_ID, "123", "owner/name").await;
    let (status, body) = get(&base, SYSTEM_ID, "allowed", &format!("?sha={SHA}")).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert_eq!(body, json!({"reason": "no_run"}));
}

#[tokio::test(flavor = "multi_thread")]
async fn reports_repository_not_linked_to_system() {
    let (_state, base) = fixture().await;
    let (status, body) = get(&base, SYSTEM_ID, "gha-main", &format!("?sha={SHA}")).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert_eq!(
        body,
        json!({"reason": "repository_not_linked", "repository": "owner/name"})
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn reports_repository_linked_under_a_different_id() {
    let (_state, base) = fixture().await;
    link(&base, SYSTEM_ID, "999", "owner/name").await;
    let (status, body) = get(&base, SYSTEM_ID, "gha-main", &format!("?sha={SHA}")).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert_eq!(body["reason"], "repository_not_linked");
    assert_eq!(body["repository"], "owner/name");
}

#[tokio::test(flavor = "multi_thread")]
async fn user_lookup_names_the_unlinked_repository_id() {
    let (_state, base) = fixture().await;
    let query = format!("?sha={SHA}&repository_id=999");
    let (status, body) = get(&base, SYSTEM_ID, "allowed", &query).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert_eq!(
        body,
        json!({"reason": "repository_not_linked", "repository": "999"})
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn commit_verdict_reports_unlinked_repository_without_auth() {
    use crate::modules::api::service::systems_service::pr_validations::service::{
        commit_verdict, Lookup,
    };
    let (state, _base) = fixture().await;
    let lookup = commit_verdict(&state, SYSTEM_ID, "owner/name", "123", SHA, None, None).unwrap();
    assert!(matches!(
        lookup,
        Lookup::NotLinked { repository } if repository.as_deref() == Some("owner/name")
    ));
}

#[tokio::test(flavor = "multi_thread")]
async fn reports_no_run_for_linked_repository_without_commit() {
    let (_state, base) = fixture().await;
    link(&base, SYSTEM_ID, "123", "owner/name").await;
    let (status, body) = get(&base, SYSTEM_ID, "gha-main", &format!("?sha={SHA}")).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert_eq!(body, json!({"reason": "no_run"}));
}
