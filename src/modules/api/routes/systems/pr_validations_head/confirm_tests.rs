use super::super::pr_validations_seed::seed_flow;
use super::super::pr_validations_test_support::{fixture, link, SYSTEM_ID};
use super::github_mock::{github_app, github_app_failing};
use crate::modules::api::service::{
    github_app_auth::GithubAppConfig,
    github_app_pull_head::pull_request_head,
    systems_repository::set_dismiss_stale_approvals,
    systems_service::pr_validations::service::{lookup, Lookup},
    AppState,
};
use axum::http::{header::AUTHORIZATION, HeaderMap, StatusCode};
use axum::response::IntoResponse;
use std::sync::Arc;

const OLD_SHA: &str = "0123456789abcdef0123456789abcdef01234567";
const NEW_SHA: &str = "fedcba9876543210fedcba9876543210fedcba98";

/// Starts a System that keeps approvals and seeds an approved Run of PR 7 on the old commit.
async fn setup() -> (Arc<AppState>, String) {
    let (state, base) = fixture().await;
    link(&base, SYSTEM_ID, "123", "owner/name").await;
    set_dismiss_stale_approvals(&state, SYSTEM_ID, false).expect("setting");
    seed_flow(&state, "flow-checkout", SYSTEM_ID);
    state
        .with_db(|db| {
            let data = r#"{"id": "run-old", "flow_id": "flow-checkout", "status": "done", "review_decision": "pass", "created_at": "2026-11-01T00:00:00Z"}"#;
            db.execute(
                "INSERT INTO runs (id, flow_id, data, created_at, github_repository_id, github_repository, github_pr_number, github_head_sha) VALUES ('run-old', 'flow-checkout', $1, '2026-11-01T00:00:00Z', '123', 'owner/name', 7, $2)",
                &[&data, &OLD_SHA],
            )?;
            Ok(())
        })
        .expect("run");
    (state, base)
}

/// Looks up the verdict of the new commit as the PR 7 workflow, with the given GitHub App.
async fn verdict(state: &AppState, app: Option<&GithubAppConfig>) -> Lookup {
    let mut headers = HeaderMap::new();
    headers.insert(AUTHORIZATION, "Bearer gha-main".parse().unwrap());
    lookup(state, &headers, SYSTEM_ID, Some(NEW_SHA), app)
        .await
        .expect("lookup")
}

#[tokio::test(flavor = "multi_thread")]
async fn confirmed_pr_head_carries_approval_over() {
    let (state, _base) = setup().await;
    let app = github_app(Some(NEW_SHA)).await;
    let found = verdict(&state, Some(app)).await;
    assert!(matches!(&found, Lookup::Found(validation) if validation.run_id == "run-old"));
}

#[tokio::test(flavor = "multi_thread")]
async fn pr_head_other_than_requested_sha_does_not_carry_approval() {
    let (state, _base) = setup().await;
    let app = github_app(Some(OLD_SHA)).await;
    assert!(matches!(verdict(&state, Some(app)).await, Lookup::NoRun));
}

/// A GitHub failure is an error, never "no run".
#[tokio::test(flavor = "multi_thread")]
async fn github_api_error_is_not_no_run() {
    let (state, _base) = setup().await;
    let app = github_app(None).await;
    let mut headers = HeaderMap::new();
    headers.insert(AUTHORIZATION, "Bearer gha-main".parse().unwrap());
    let error = lookup(&state, &headers, SYSTEM_ID, Some(NEW_SHA), Some(app))
        .await
        .err()
        .expect("an error");
    assert_eq!(
        error.into_response().status(),
        StatusCode::SERVICE_UNAVAILABLE
    );
}

/// A repository id that is not a number fails before GitHub is asked, so it is our fault.
#[tokio::test]
async fn bad_repository_id_is_a_server_error() {
    let app = github_app(Some(NEW_SHA)).await;
    let error = pull_request_head(
        &reqwest::Client::new(),
        Some(app),
        "owner/name",
        "not-a-number",
        7,
    )
    .await
    .err()
    .expect("an error");
    assert_eq!(
        error.into_response().status(),
        StatusCode::INTERNAL_SERVER_ERROR
    );
}

/// A missing `pull_requests: read` permission still answers "no run", as before.
#[tokio::test]
async fn missing_permission_answers_no_run() {
    let app = github_app_failing(StatusCode::FORBIDDEN, StatusCode::OK).await;
    let head = pull_request_head(&reqwest::Client::new(), Some(app), "owner/name", "123", 7).await;
    assert!(matches!(head, Ok(None)), "{head:?}");
}

#[tokio::test(flavor = "multi_thread")]
async fn missing_github_app_does_not_carry_approval() {
    let (state, _base) = setup().await;
    assert!(matches!(verdict(&state, None).await, Lookup::NoRun));
}
