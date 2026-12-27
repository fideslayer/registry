//! Failure kinds of the Run check publisher: Post, Sign and Timeout.
use std::time::Duration;

use axum::http::StatusCode;
use opentelemetry::trace::TracerProvider as _;
use opentelemetry_sdk::trace::{InMemorySpanExporter, SdkTracerProvider};
use tracing::Instrument;
use tracing_subscriber::layer::SubscriberExt;

use super::super::pr_validations_seed::{seed_flow, seed_run, RunSeed};
use super::super::pr_validations_test_support::{fixture, link, SHA, SYSTEM_ID};
use super::github_mock::github_app_failing;
use crate::modules::api::service::{
    github_app_auth::GithubAppConfig,
    github_app_check_lock::check_post_lock,
    github_app_check_span::{run_publish_span, FailureKind},
    github_app_checks::publish_attempt,
    AppState,
};
use std::sync::Arc;

const LIMIT: Duration = Duration::from_secs(30);

/// Seeds a linked System with one passing Run and returns the state and the Run commit key.
async fn setup() -> (Arc<AppState>, (String, String)) {
    let (state, base) = fixture().await;
    link(&base, SYSTEM_ID, "123", "owner/name").await;
    seed_flow(&state, "flow-checkout", SYSTEM_ID);
    let run = RunSeed {
        id: "run-1",
        flow_id: "flow-checkout",
        repository_id: "123",
        created_at: "2026-11-01T00:00:00Z",
        status: "done",
        review: Some("pass"),
    };
    seed_run(&state, &run);
    (state, ("123".to_string(), SHA.to_string()))
}

async fn failure_of(app: &GithubAppConfig, limit: Duration) -> FailureKind {
    let (state, key) = setup().await;
    let result = publish_attempt(&state, "run-1", app, &key, limit).await;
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

/// The attributes of the check run span after one publish against a failing GitHub.
async fn check_run_attributes(token: StatusCode, post: StatusCode) -> Vec<(String, String)> {
    let exporter = InMemorySpanExporter::default();
    let provider = SdkTracerProvider::builder()
        .with_simple_exporter(exporter.clone())
        .build();
    let layer = tracing_opentelemetry::layer().with_tracer(provider.tracer("registry-test"));
    let _guard = tracing::subscriber::set_default(tracing_subscriber::registry().with(layer));
    let app = github_app_failing(token, post).await;
    let (state, key) = setup().await;
    let publish = publish_attempt(&state, "run-1", app, &key, LIMIT);
    assert!(publish.instrument(run_publish_span("run-1")).await.is_err());
    let spans = exporter.get_finished_spans().expect("finished spans");
    let span = spans
        .iter()
        .find(|data| data.name == "github_app_check_run");
    let attributes = &span.expect("check run span").attributes;
    attributes
        .iter()
        .filter(|kv| kv.key.as_str().starts_with("http."))
        .map(|kv| (kv.key.to_string(), kv.value.to_string()))
        .collect()
}

#[tokio::test]
async fn failed_check_run_post_records_method_and_status_on_its_span() {
    let found = check_run_attributes(StatusCode::OK, StatusCode::INTERNAL_SERVER_ERROR).await;
    let pair = |key: &str, value: &str| (key.to_string(), value.to_string());
    assert_eq!(
        found,
        [
            pair("http.request.method", "POST"),
            pair("http.response.status_code", "500")
        ]
    );
}

#[tokio::test]
async fn failed_token_call_leaves_no_method_or_status_on_the_check_run_span() {
    let found = check_run_attributes(StatusCode::INTERNAL_SERVER_ERROR, StatusCode::OK).await;
    assert_eq!(found, []);
}
