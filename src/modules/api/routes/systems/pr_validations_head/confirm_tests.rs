use super::super::pr_validations_seed::seed_flow;
use super::super::pr_validations_test_support::{fixture, link, SYSTEM_ID};
use super::github_mock::{github_app, github_app_failing, github_app_seen};
use crate::modules::api::service::{
    github_app_auth::GithubAppConfig,
    systems_repository::set_dismiss_stale_approvals,
    systems_service::pr_validations::service::{lookup, Lookup},
    ApiError, AppState,
};
use axum::{
    body::to_bytes,
    http::{header::AUTHORIZATION, HeaderMap, StatusCode},
    response::IntoResponse,
};
use std::sync::Arc;

const OLD_SHA: &str = "0123456789abcdef0123456789abcdef01234567";
const NEW_SHA: &str = "fedcba9876543210fedcba9876543210fedcba98";

/// Starts a System that keeps approvals and seeds a Run of PR 7 on the old commit with the given decision.
async fn setup_with(review_decision: &str) -> (Arc<AppState>, String) {
    let (state, base) = fixture().await;
    link(&base, SYSTEM_ID, "123", "owner/name").await;
    set_dismiss_stale_approvals(&state, SYSTEM_ID, false).expect("setting");
    seed_flow(&state, "flow-checkout", SYSTEM_ID);
    state
        .with_db(|db| {
            let data = format!(r#"{{"id": "run-old", "flow_id": "flow-checkout", "status": "done", "review_decision": "{review_decision}", "created_at": "2026-11-01T00:00:00Z"}}"#);
            db.execute(
                "INSERT INTO runs (id, flow_id, data, created_at, github_repository_id, github_repository, github_pr_number, github_head_sha) VALUES ('run-old', 'flow-checkout', $1, '2026-11-01T00:00:00Z', '123', 'owner/name', 7, $2)",
                &[&data, &OLD_SHA],
            )?;
            Ok(())
        })
        .expect("run");
    (state, base)
}

/// Seeds an approved Run of PR 7 on the old commit.
async fn setup() -> (Arc<AppState>, String) {
    setup_with("pass").await
}

/// Looks up the verdict of the new commit as the PR 7 workflow, with the given GitHub App.
async fn attempt(state: &AppState, app: Option<&GithubAppConfig>) -> Result<Lookup, ApiError> {
    let mut headers = HeaderMap::new();
    headers.insert(AUTHORIZATION, "Bearer gha-main".parse().unwrap());
    lookup(state, &headers, SYSTEM_ID, Some(NEW_SHA), app).await
}

async fn verdict(state: &AppState, app: Option<&GithubAppConfig>) -> Lookup {
    attempt(state, app).await.expect("lookup")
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

#[tokio::test(flavor = "multi_thread")]
async fn github_read_failure_answers_unavailable_not_no_run() {
    let (state, _base) = setup().await;
    let app = github_app(None).await;
    let error = attempt(&state, Some(app)).await.err().expect("error");
    assert!(matches!(error, ApiError::GitHubUnavailable(_)));
    // The gate sends no other-repository hint, so the client text must not name repository_id.
    let response = error.into_response();
    let bytes = to_bytes(response.into_body(), usize::MAX)
        .await
        .expect("body");
    assert!(!String::from_utf8_lossy(&bytes).contains("repository_id"));
}

#[tokio::test(flavor = "multi_thread")]
async fn forbidden_token_answers_unavailable_not_no_run() {
    let (state, _base) = setup().await;
    let app = github_app_failing(StatusCode::FORBIDDEN, StatusCode::OK).await;
    assert!(matches!(
        attempt(&state, Some(app)).await,
        Err(ApiError::GitHubUnavailable(_))
    ));
}

#[tokio::test(flavor = "multi_thread")]
async fn missing_pull_request_does_not_carry_approval() {
    let (state, _base) = setup().await;
    let app = github_app_failing(StatusCode::OK, StatusCode::NOT_FOUND).await;
    assert!(matches!(verdict(&state, Some(app)).await, Lookup::NoRun));
}

#[tokio::test(flavor = "multi_thread")]
async fn missing_github_app_does_not_carry_approval() {
    let (state, _base) = setup().await;
    assert!(matches!(verdict(&state, None).await, Lookup::NoRun));
}

#[tokio::test(flavor = "multi_thread")]
async fn no_record_to_carry_over_does_not_ask_github() {
    let (state, base) = fixture().await;
    link(&base, SYSTEM_ID, "123", "owner/name").await;
    set_dismiss_stale_approvals(&state, SYSTEM_ID, false).expect("setting");
    seed_flow(&state, "flow-checkout", SYSTEM_ID);
    let (app, seen) = github_app_seen(Some(NEW_SHA)).await;
    assert!(matches!(verdict(&state, Some(app)).await, Lookup::NoRun));
    assert!(seen.lock().unwrap().is_empty(), "GitHub was asked");
}

#[tokio::test(flavor = "multi_thread")]
async fn failing_github_without_record_answers_no_run() {
    let (state, base) = fixture().await;
    link(&base, SYSTEM_ID, "123", "owner/name").await;
    set_dismiss_stale_approvals(&state, SYSTEM_ID, false).expect("setting");
    seed_flow(&state, "flow-checkout", SYSTEM_ID);
    let app = github_app_failing(StatusCode::FORBIDDEN, StatusCode::OK).await;
    assert!(matches!(verdict(&state, Some(app)).await, Lookup::NoRun));
}

// Stated limit: an earlier Run that is not approved still makes GitHub get asked.
#[tokio::test(flavor = "multi_thread")]
async fn earlier_run_not_approved_still_asks_github() {
    let (state, _base) = setup_with("block").await;
    let (app, seen) = github_app_seen(Some(NEW_SHA)).await;
    assert!(matches!(verdict(&state, Some(app)).await, Lookup::NoRun));
    assert!(!seen.lock().unwrap().is_empty(), "GitHub was not asked");
}

#[tokio::test(flavor = "multi_thread")]
async fn failed_existence_read_is_a_database_error() {
    let (state, _base) = setup().await;
    state
        .with_db(|db| {
            db.execute("UPDATE flows SET data = '{'", &[])?;
            Ok(())
        })
        .expect("break flow");
    let app = github_app(Some(NEW_SHA)).await;
    let mut headers = HeaderMap::new();
    headers.insert(AUTHORIZATION, "Bearer gha-main".parse().unwrap());
    let result = lookup(&state, &headers, SYSTEM_ID, Some(NEW_SHA), Some(app)).await;
    assert!(matches!(result, Err(ApiError::DbRead(_))));
}
