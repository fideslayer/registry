use serde_json::{json, Value};

#[path = "pr_validations_carry/not_applicable_view_tests.rs"]
mod carry_not_applicable_view_tests;
#[path = "pr_validations_carry/order_tests.rs"]
mod carry_order_tests;
#[path = "pr_validations_carry/user_parity_tests.rs"]
mod carry_user_parity_tests;
#[path = "pr_validations_policy/coverage_tests.rs"]
mod coverage_tests;
#[path = "pr_validations_policy/enforcement_tests.rs"]
mod enforcement_tests;
#[path = "pr_validations_verdict/flow_batch_tests.rs"]
mod flow_batch_tests;
#[path = "pr_validations_github/key.rs"]
mod github_key;
#[path = "pr_validations_verdict/github_limit_tests.rs"]
mod github_limit_tests;
#[path = "pr_validations_github/mock.rs"]
mod github_mock;
#[path = "pr_validations_github/routes.rs"]
mod github_routes;
#[path = "pr_validations_head/confirm_tests.rs"]
mod head_confirm_tests;
#[path = "pr_validations_head/error_tests.rs"]
mod head_error_tests;
#[path = "pr_validations_head/span_capture.rs"]
mod head_span_capture;
#[path = "pr_validations_head/trace_tests.rs"]
mod head_trace_tests;
#[path = "pr_validations_scenarios/human_review_tests.rs"]
mod human_review_tests;
#[path = "pr_validations_keep_approval/tests.rs"]
mod keep_approval_tests;
#[path = "pr_republish/tests.rs"]
mod pr_republish_tests;
#[path = "pr_validations_scenarios/pull_request_tests.rs"]
mod pull_request_tests;
#[path = "pr_validations_github/run_publish_failure_tests.rs"]
mod run_publish_failure_tests;
#[path = "pr_validations_config/token_cache_tests.rs"]
mod token_cache_tests;
#[path = "pr_validations_verdict/github_failure/stays_tests.rs"]
mod verdict_github_failure_stays_tests;
#[path = "pr_validations_verdict/github_failure/tests.rs"]
mod verdict_github_failure_tests;
#[path = "pr_validations_config/web_app_url_tests.rs"]
mod web_app_url_tests;
#[path = "pr_validations_github/webhook_publish_failure_tests.rs"]
mod webhook_publish_failure_tests;

#[path = "pr_validations_scenarios/not_found_tests.rs"]
/// Verifies a linked System whose row is gone answers 404.
mod not_found_tests;

const OLD: &str = "2026-11-01T00:00:00Z";

/// Seeds one Run of the System's linked repository and returns the verdict body.
async fn verdict_of(status: &str, review: Option<&str>) -> Value {
    web_app_url_tests::verdict_with_web_app_url(None, status, review).await
}

#[tokio::test(flavor = "multi_thread")]
async fn passing_review_approves() {
    let body = verdict_of("done", Some("pass")).await;
    assert_eq!(
        body,
        json!({"status": "approved", "run_id": "run-1", "report_url": null, "pull_request": {"repository": "owner/name", "number": 7, "title": null, "head_sha": super::pr_validations_test_support::SHA, "url": "https://github.com/owner/name/pull/7"}, "flows_passed": 1, "flows_total": 1, "evidence_satisfied": 0, "evidence_required": 0})
    );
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
