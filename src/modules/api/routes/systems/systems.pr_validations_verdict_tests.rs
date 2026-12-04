use super::pr_validations_seed::{seed_flow, seed_run, RunSeed};
use super::pr_validations_test_support::{fixture_with_web_app_url, get, link, SHA, SYSTEM_ID};
use reqwest::StatusCode;
use serde_json::{json, Value};

#[path = "systems.pr_validations_carry_order_tests.rs"]
mod carry_order_tests;
#[path = "systems.pr_validations_github_key.rs"]
mod github_key;
#[path = "systems.pr_validations_github_mock.rs"]
mod github_mock;
#[path = "systems.pr_validations_head_confirm_tests.rs"]
mod head_confirm_tests;
#[path = "systems.pr_validations_human_review_tests.rs"]
mod human_review_tests;
#[path = "systems.pr_validations_keep_approval_tests.rs"]
mod keep_approval_tests;

#[path = "systems.pr_validations_not_found_tests.rs"]
/// Verifies a linked System whose row is gone answers 404.
mod not_found_tests;

const OLD: &str = "2026-11-01T00:00:00Z";

/// Seeds one Run of the System's linked repository and returns the verdict body.
async fn verdict_of(status: &str, review: Option<&str>) -> Value {
    verdict_with_web_app_url(None, status, review).await
}

/// Like `verdict_of`, with an explicit `WEB_APP_URL` setting.
async fn verdict_with_web_app_url(
    web_app_url: Option<&str>,
    status: &str,
    review: Option<&str>,
) -> Value {
    let (state, base) = fixture_with_web_app_url(web_app_url).await;
    link(&base, SYSTEM_ID, "123", "owner/name").await;
    seed_flow(&state, "flow-checkout", SYSTEM_ID);
    let run = RunSeed {
        id: "run-1",
        flow_id: "flow-checkout",
        repository_id: "123",
        created_at: OLD,
        status,
        review,
    };
    seed_run(&state, &run);
    let (code, body) = get(&base, SYSTEM_ID, "gha-main", &format!("?sha={SHA}")).await;
    assert_eq!(code, StatusCode::OK, "{status} {review:?}");
    body
}

#[tokio::test(flavor = "multi_thread")]
async fn passing_review_approves() {
    let body = verdict_of("done", Some("pass")).await;
    assert_eq!(
        body,
        json!({"status": "approved", "run_id": "run-1", "report_url": null})
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn valid_web_app_url_links_the_run_report() {
    let body =
        verdict_with_web_app_url(Some("https://app.example.com/"), "done", Some("pass")).await;
    assert_eq!(
        body,
        json!({"status": "approved", "run_id": "run-1", "report_url": "https://app.example.com/runs/run-1"})
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn invalid_web_app_url_leaves_the_report_unset() {
    let body = verdict_with_web_app_url(Some("http://app.example.com"), "done", Some("pass")).await;
    assert_eq!(body["report_url"], Value::Null);
}

#[tokio::test(flavor = "multi_thread")]
async fn review_exception_approves() {
    assert_eq!(
        verdict_of("done", Some("exception")).await["status"],
        "approved"
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn blocking_review_rejects() {
    assert_eq!(
        verdict_of("done", Some("block")).await["status"],
        "rejected"
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn failed_stopped_or_blocked_run_fails() {
    for status in ["failed", "stopped", "blocked"] {
        assert_eq!(
            verdict_of(status, None).await["status"],
            "failed",
            "{status}"
        );
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn unfinished_or_unreviewed_run_is_pending() {
    for (status, review) in [("running", None), ("ready", None), ("done", None)] {
        assert_eq!(
            verdict_of(status, review).await["status"],
            "pending",
            "{status}"
        );
    }
}
