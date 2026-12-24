//! A carried-over "not applicable" record reads the same in the check, the gate and the web view.
use super::super::pr_validations_test_support::{fixture, link, SHA, SYSTEM_ID};
use super::github_mock::{github_app, github_app_failing};
use crate::modules::api::service::{
    github_app_auth::GithubAppConfig,
    github_app_webhook_delivery::PullTarget,
    github_app_webhook_target::check_body_for,
    systems_repository::set_dismiss_stale_approvals,
    systems_service::pr_validations::not_applicable_view::{read_reason, NotApplicableViewQuery},
    ApiError, AppState,
};
use axum::http::{header::AUTHORIZATION, HeaderMap, StatusCode};
use std::sync::Arc;

const NEW_SHA: &str = "fedcba9876543210fedcba9876543210fedcba98";

/// Records PR 7 as not applicable on the first commit, with the given approval scope.
async fn setup(dismiss_stale_approvals: bool) -> Arc<AppState> {
    let (state, base) = fixture().await;
    link(&base, SYSTEM_ID, "123", "owner/name").await;
    set_dismiss_stale_approvals(&state, SYSTEM_ID, dismiss_stale_approvals).expect("setting");
    state
        .with_db(|db| {
            db.execute(
                "INSERT INTO workspace_validation_settings (workspace_id, allow_not_applicable_validation, updated_by, updated_at) VALUES ('workspace-main', true, 'auth0|owner', '2026-11-02T00:00:00Z')",
                &[],
            )?;
            db.execute(
                "INSERT INTO pr_not_applicable_records (repository_id, pr_number, head_sha, system_id, reason, recorded_by, recorded_at) VALUES ('123', 7, $1, $2, 'docs only', 'auth0|editor', '2026-11-02T00:00:00Z')",
                &[&SHA, &SYSTEM_ID],
            )?;
            Ok(())
        })
        .expect("record");
    state
}

/// Reads the web view reason of one commit of PR 7 as a signed-in user.
async fn view(
    state: &AppState,
    sha: &str,
    app: Option<&GithubAppConfig>,
) -> Result<String, ApiError> {
    let mut headers = HeaderMap::new();
    headers.insert(AUTHORIZATION, "Bearer allowed".parse().unwrap());
    let query = NotApplicableViewQuery {
        repository_id: None,
        pr_number: 7,
        sha: sha.to_string(),
    };
    let found = read_reason(state, SYSTEM_ID, &query, &headers, app).await;
    found.map(|view| view.reason)
}

/// Returns the conclusion of the check that the webhook posts for a new push to PR 7.
fn pushed_check(state: &AppState) -> String {
    let target = PullTarget {
        repository_id: "123".to_string(),
        repository: "owner/name".to_string(),
        pr_number: 7,
        head_sha: NEW_SHA.to_string(),
    };
    let (_, _, body) = check_body_for(state, &target)
        .expect("body")
        .expect("check");
    body["conclusion"].as_str().unwrap_or_default().to_string()
}

#[tokio::test(flavor = "multi_thread")]
async fn check_and_view_both_carry_the_record_to_the_new_head() {
    let state = setup(false).await;
    let app = github_app(Some(NEW_SHA)).await;
    assert_eq!(pushed_check(&state), "success");
    let reason = view(&state, NEW_SHA, Some(app)).await.expect("reason");
    assert_eq!(reason, "docs only");
}

#[tokio::test(flavor = "multi_thread")]
async fn view_does_not_carry_to_a_commit_that_is_not_the_pull_head() {
    let state = setup(false).await;
    let app = github_app(Some(SHA)).await;
    assert!(matches!(
        view(&state, NEW_SHA, Some(app)).await,
        Err(ApiError::NotFound)
    ));
    assert!(matches!(
        view(&state, NEW_SHA, None).await,
        Err(ApiError::NotFound)
    ));
}

#[tokio::test(flavor = "multi_thread")]
async fn check_and_view_both_drop_the_record_when_stale_approvals_are_dismissed() {
    let state = setup(true).await;
    let app = github_app(Some(NEW_SHA)).await;
    assert_ne!(pushed_check(&state), "success");
    assert!(matches!(
        view(&state, NEW_SHA, Some(app)).await,
        Err(ApiError::NotFound)
    ));
}

#[tokio::test(flavor = "multi_thread")]
async fn view_says_that_github_failed_and_not_that_no_record_exists() {
    let state = setup(false).await;
    let app = github_app(None).await;
    assert!(matches!(
        view(&state, NEW_SHA, Some(app)).await,
        Err(ApiError::GitHubUnavailable(_))
    ));
}

#[tokio::test(flavor = "multi_thread")]
async fn view_reports_unavailable_when_the_app_may_not_read_pull_requests() {
    let state = setup(false).await;
    let app = github_app_failing(StatusCode::FORBIDDEN, StatusCode::OK).await;
    assert!(matches!(
        view(&state, NEW_SHA, Some(app)).await,
        Err(ApiError::GitHubUnavailable(_))
    ));
}

#[tokio::test(flavor = "multi_thread")]
async fn view_does_not_ask_github_when_stale_approvals_are_dismissed() {
    let state = setup(true).await;
    let app = github_app(None).await;
    assert!(matches!(
        view(&state, NEW_SHA, Some(app)).await,
        Err(ApiError::NotFound)
    ));
}
