use super::super::pr_validations_seed::{seed_flow, seed_run, RunSeed};
use super::super::pr_validations_test_support::{
    fixture_with_web_app_url, get, link, SHA, SYSTEM_ID,
};
use super::OLD;
use reqwest::StatusCode;
use serde_json::{json, Value};

/// Seeds one Run of the System's linked repository with an explicit `WEB_APP_URL`.
pub(super) async fn verdict_with_web_app_url(
    web_app_url: Option<&str>,
    status: &str,
    review: Option<&str>,
) -> Value {
    let (state, base) = fixture_with_web_app_url(web_app_url, Some("webhook-test-secret")).await;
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
