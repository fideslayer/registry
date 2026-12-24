//! A GitHub failure on the pull request lookup of a user caller answers 503, and never reads as no run.
use super::super::pr_validations_seed::seed_flow;
use super::super::pr_validations_test_support::{fixture, link, SHA, SYSTEM_ID};
use super::github_mock::github_app_failing;
use crate::modules::api::service::{
    systems_service::pr_validations::service::{lookup, Lookup},
    ApiError, AppState,
};
use axum::{
    body::to_bytes,
    http::{header::AUTHORIZATION, HeaderMap, StatusCode},
    response::IntoResponse,
};

/// Reads the verdict of the commit for a user, with the GitHub answers of the token and the pull request calls.
pub(super) async fn read(
    state: &AppState,
    token: StatusCode,
    pull: StatusCode,
) -> Result<Lookup, ApiError> {
    let mut headers = HeaderMap::new();
    headers.insert(AUTHORIZATION, "Bearer allowed".parse().unwrap());
    let app = github_app_failing(token, pull).await;
    lookup(state, &headers, SYSTEM_ID, Some(SHA), Some(app)).await
}

/// Reads a failed lookup: the status and the body that the client gets. It must be a GitHub failure.
async fn refused(state: &AppState, token: StatusCode, pull: StatusCode) -> (StatusCode, String) {
    let error = read(state, token, pull).await.err().expect("error");
    assert!(matches!(error, ApiError::GitHubUnavailable(_)));
    let response = error.into_response();
    let status = response.status();
    let bytes = to_bytes(response.into_body(), usize::MAX)
        .await
        .expect("body");
    (status, String::from_utf8_lossy(&bytes).into_owned())
}

/// Seeds an approved Run of PR 7 on the commit, for repository 123.
fn seed_approved(state: &AppState) {
    seed_flow(state, "flow-checkout", SYSTEM_ID);
    state
        .with_db(|db| {
            let data = r#"{"id": "run-new", "flow_id": "flow-checkout", "status": "done", "review_decision": "pass", "created_at": "2026-11-01T00:00:00Z"}"#;
            db.execute(
                "INSERT INTO runs (id, flow_id, data, created_at, github_repository_id, github_repository, github_pr_number, github_head_sha) VALUES ('run-new', 'flow-checkout', $1, '2026-11-01T00:00:00Z', '123', 'owner/name', 7, $2)",
                &[&data, &SHA],
            )?;
            Ok(())
        })
        .expect("run");
}

#[tokio::test(flavor = "multi_thread")]
async fn a_failed_token_or_pull_answers_503() {
    let (state, base) = fixture().await;
    link(&base, SYSTEM_ID, "123", "owner/name").await;
    let mut bodies = Vec::new();
    for (token, pull) in [
        (StatusCode::OK, StatusCode::INTERNAL_SERVER_ERROR),
        (StatusCode::FORBIDDEN, StatusCode::OK),
        (StatusCode::UNPROCESSABLE_ENTITY, StatusCode::OK),
        (StatusCode::INTERNAL_SERVER_ERROR, StatusCode::OK),
    ] {
        let (status, body) = refused(&state, token, pull).await;
        assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE);
        bodies.push(body);
    }
    // bodies[0] is the pull 500 case; bodies[1] is the forbidden token case.
    assert_ne!(bodies[1], bodies[0]);
}

#[tokio::test(flavor = "multi_thread")]
async fn a_rejected_app_credential_is_our_setup_fault() {
    let (state, base) = fixture().await;
    link(&base, SYSTEM_ID, "123", "owner/name").await;
    let error = read(&state, StatusCode::UNAUTHORIZED, StatusCode::OK)
        .await
        .err()
        .expect("error");
    assert!(matches!(error, ApiError::GithubSetup(_)));
}

#[tokio::test(flavor = "multi_thread")]
async fn a_failing_second_link_never_gives_the_recorded_verdict() {
    let (state, base) = fixture().await;
    link(&base, SYSTEM_ID, "123", "owner/name").await;
    link(&base, SYSTEM_ID, "456", "owner/other").await;
    seed_approved(&state);
    let (status, _) = refused(&state, StatusCode::OK, StatusCode::INTERNAL_SERVER_ERROR).await;
    assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE);
}

#[tokio::test(flavor = "multi_thread")]
async fn a_repository_id_that_is_not_a_number_is_not_our_app_setup() {
    let (state, base) = fixture().await;
    // Too large for a u64, so it passes the link check but does not parse.
    link(&base, SYSTEM_ID, "99999999999999999999", "owner/name").await;
    let error = read(&state, StatusCode::OK, StatusCode::OK)
        .await
        .err()
        .expect("error");
    assert!(matches!(
        error,
        ApiError::RepositoryLink {
            repository: _,
            detail: _
        }
    ));
    let response = error.into_response();
    assert_eq!(response.status(), StatusCode::INTERNAL_SERVER_ERROR);
    let bytes = to_bytes(response.into_body(), usize::MAX)
        .await
        .expect("body");
    let body = String::from_utf8_lossy(&bytes);
    assert!(body.contains("owner/name"), "{body}");
    assert!(!body.contains("Try again later"), "{body}");
}
