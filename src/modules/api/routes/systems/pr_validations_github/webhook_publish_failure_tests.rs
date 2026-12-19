//! Failure kinds of the webhook check publisher: Post, Sign and Timeout.
use std::time::Duration;

use axum::http::StatusCode;

use super::super::pr_validations_test_support::{fixture, link, SHA, SYSTEM_ID};
use super::github_mock::github_app_failing;
use crate::modules::api::service::{
    github_app_auth::GithubAppConfig, github_app_check_lock::check_post_lock,
    github_app_check_span::FailureKind, github_app_webhook_delivery::PullTarget,
    github_app_webhook_publish::publish_attempt,
};

const LIMIT: Duration = Duration::from_secs(30);

/// Publishes the check of PR 7 on a linked System that has no Run, which still yields a check body.
async fn failure_of(app: &GithubAppConfig, limit: Duration) -> FailureKind {
    let (state, base) = fixture().await;
    link(&base, SYSTEM_ID, "123", "owner/name").await;
    let target = PullTarget {
        repository_id: "123".to_string(),
        repository: "owner/name".to_string(),
        pr_number: 7,
        head_sha: SHA.to_string(),
    };
    let result = publish_attempt(state, target, app, limit).await;
    result.expect_err("publish fails").0
}

#[tokio::test(flavor = "multi_thread")]
async fn github_answering_500_is_a_post_failure() {
    let app = github_app_failing(StatusCode::OK, StatusCode::INTERNAL_SERVER_ERROR).await;
    assert_eq!(failure_of(app, LIMIT).await, FailureKind::Post);
}

#[tokio::test(flavor = "multi_thread")]
async fn bad_private_key_is_a_sign_failure() {
    let good = github_app_failing(StatusCode::OK, StatusCode::OK).await;
    let app = GithubAppConfig {
        private_key: "not a key".to_string(),
        app_id: good.app_id.clone(),
        api_url: good.api_url.clone(),
    };
    assert_eq!(failure_of(&app, LIMIT).await, FailureKind::Sign);
}

#[tokio::test(flavor = "multi_thread")]
async fn held_post_lock_is_a_timeout_failure() {
    let app = github_app_failing(StatusCode::OK, StatusCode::OK).await;
    let _held = check_post_lock("123", SHA).lock().await;
    assert_eq!(
        failure_of(app, Duration::from_millis(50)).await,
        FailureKind::Timeout
    );
}
