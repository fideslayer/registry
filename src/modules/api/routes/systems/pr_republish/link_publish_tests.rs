//! A PUT of a link publishes the check of the open pull request, from the request to GitHub.
use std::sync::{Arc, Mutex};
use std::time::Duration;

use axum::{body::to_bytes, extract::Request, Json, Router};
use reqwest::Method;
use serde_json::{json, Value};

use super::super::github_key::TEST_APP_KEY;
use crate::modules::api::service_tests::pr_validations_seed::{seed_flow, seed_run, RunSeed};
use crate::modules::api::service_tests::pr_validations_test_support::{
    fixture_with_web_app_url, OTHER_SYSTEM_ID, SHA, SYSTEM_ID,
};

/// Check run bodies that GitHub received.
pub(super) type Posted = Arc<Mutex<Vec<Value>>>;

/// Starts a GitHub stub with one open pull request, turns the App on and starts the registry.
pub(super) async fn start() -> (
    Posted,
    String,
    std::sync::Arc<crate::modules::api::service::AppState>,
) {
    let posted = Posted::default();
    let kept = Arc::clone(&posted);
    let router = Router::new().fallback(move |request: Request| {
        let kept = Arc::clone(&kept);
        async move {
            let path = request.uri().path().to_string();
            if path.ends_with("/check-runs") {
                let bytes = to_bytes(request.into_body(), usize::MAX).await.unwrap();
                let body = serde_json::from_slice(&bytes).unwrap();
                kept.lock().unwrap().push(body);
            }
            if path.ends_with("/pulls") {
                return Json(json!([{"number": 7, "head": {"sha": SHA}}]));
            }
            Json(json!({"id": 9, "token": "t", "expires_at": "2099-01-01T00:00:00Z"}))
        }
    });
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();
    tokio::spawn(async move { axum::serve(listener, router).await.unwrap() });
    // The App settings are read once per process, and nextest runs each test in its own process.
    std::env::set_var("GITHUB_APP_ID", "1");
    std::env::set_var("GITHUB_APP_PRIVATE_KEY", TEST_APP_KEY);
    std::env::set_var("GITHUB_API_URL", format!("http://{address}"));
    let (state, base) = fixture_with_web_app_url(Some("https://app.example.com"), None).await;
    (posted, base, state)
}

/// Sends one request for the link of repository 123.
pub(super) async fn send(base: &str, method: Method, system_id: &str, body: Value) {
    let url = format!("{base}/systems/{system_id}/github-repositories/123");
    let request = reqwest::Client::new().request(method, url);
    let answer = request.bearer_auth("allowed").json(&body).send().await;
    assert!(answer.unwrap().status().is_success());
}

/// Waits until the background work ends, then gives the title of each check and the System in its
/// details link.
pub(super) async fn checks(posted: &Posted) -> Vec<(String, String)> {
    tokio::time::sleep(Duration::from_secs(1)).await;
    let bodies = posted.lock().unwrap().clone();
    let system = |link: &str| {
        let known = [SYSTEM_ID, OTHER_SYSTEM_ID];
        let found = known.iter().find(|id| link.contains(**id));
        found.map_or_else(|| link.to_string(), ToString::to_string)
    };
    bodies
        .iter()
        .map(|body| {
            assert_eq!(body["head_sha"], SHA);
            let title = body["output"]["title"].as_str().unwrap_or_default();
            let link = body["details_url"].as_str().unwrap_or_default();
            (title.to_string(), system(link))
        })
        .collect()
}

/// Names an expected check.
pub(super) fn check(title: &str, system_id: &str) -> (String, String) {
    (format!("FidesLayer: {title}"), system_id.to_string())
}

#[tokio::test(flavor = "multi_thread")]
async fn a_new_link_and_a_changed_gate_value_publish_the_check_of_this_system() {
    let (posted, base, _state) = start().await;
    let plain = json!({"repository": "owner/name"});
    send(&base, Method::PUT, SYSTEM_ID, plain.clone()).await;
    let mut expected = vec![check("no run", SYSTEM_ID)];
    assert_eq!(checks(&posted).await, expected);
    let off = json!({"repository": "owner/name", "pr_gate_enforcement": false});
    send(&base, Method::PUT, SYSTEM_ID, off).await;
    expected.push(check("enforcement off", SYSTEM_ID));
    assert_eq!(checks(&posted).await, expected);
    // The same values again publish nothing.
    send(&base, Method::PUT, SYSTEM_ID, plain).await;
    assert_eq!(checks(&posted).await, expected);
}

#[tokio::test(flavor = "multi_thread")]
async fn each_link_request_of_a_system_with_two_repositories_starts_its_own_republish() {
    let (posted, base, _state) = start().await;
    let first = json!({"repository": "owner/web"});
    let url = format!("{base}/systems/{SYSTEM_ID}/github-repositories/123");
    send_to(&url, Method::PUT, first).await;
    let mut expected = vec![check("no run", SYSTEM_ID)];
    assert_eq!(checks(&posted).await, expected);
    // A second repository of the same System starts one republish, for the new link only.
    let second = json!({"repository": "owner/api", "pr_gate_enforcement": false});
    let url = format!("{base}/systems/{SYSTEM_ID}/github-repositories/456");
    send_to(&url, Method::PUT, second).await;
    expected.push(check("enforcement off", SYSTEM_ID));
    assert_eq!(checks(&posted).await, expected);
    // Renaming the first repository keeps its gate values, so it publishes nothing.
    let rename = json!({"repository": "owner/app"});
    let url = format!("{base}/systems/{SYSTEM_ID}/github-repositories/123");
    send_to(&url, Method::PUT, rename).await;
    assert_eq!(checks(&posted).await, expected);
}

/// Sends one request to the given link URL and asserts success.
async fn send_to(url: &str, method: Method, body: Value) {
    let request = reqwest::Client::new().request(method, url);
    let answer = request.bearer_auth("allowed").json(&body).send().await;
    assert!(answer.unwrap().status().is_success());
}

#[tokio::test(flavor = "multi_thread")]
async fn a_repository_that_two_systems_link_gets_no_check_until_one_link_is_removed() {
    let (posted, base, _state) = start().await;
    let plain = json!({"repository": "owner/name"});
    send(&base, Method::PUT, SYSTEM_ID, plain.clone()).await;
    let old = vec![check("no run", SYSTEM_ID)];
    assert_eq!(checks(&posted).await, old);
    send(&base, Method::PUT, OTHER_SYSTEM_ID, plain.clone()).await;
    assert_eq!(checks(&posted).await, old);
    send(&base, Method::DELETE, OTHER_SYSTEM_ID, json!({})).await;
    // The move of a repository: remove the old link first, then add the new link.
    send(&base, Method::DELETE, SYSTEM_ID, json!({})).await;
    send(&base, Method::PUT, OTHER_SYSTEM_ID, plain).await;
    let moved = [old, vec![check("no run", OTHER_SYSTEM_ID)]].concat();
    assert_eq!(checks(&posted).await, moved);
}

/// Sends one authorized request below the API base and expects success.
async fn call(base: &str, method: Method, path: &str, body: Value) {
    let url = format!("{base}/{path}");
    let answer = reqwest::Client::new()
        .request(method, url.clone())
        .bearer_auth("allowed")
        .json(&body)
        .send()
        .await
        .unwrap();
    let status = answer.status();
    let text = answer.text().await.unwrap_or_default();
    assert!(status.is_success(), "{url} answered {status}: {text}");
}

#[tokio::test(flavor = "multi_thread")]
async fn an_area_change_after_a_not_covered_review_posts_a_new_check_run() {
    let (posted, base, state) = start().await;
    send(
        &base,
        Method::PUT,
        SYSTEM_ID,
        json!({"repository": "owner/name"}),
    )
    .await;
    // A run with a passing review on the head: its verdict stays "not covered" while an area is uncovered.
    seed_flow(&state, "flow-801", SYSTEM_ID);
    seed_run(
        &state,
        &RunSeed {
            id: "run-801",
            flow_id: "flow-801",
            repository_id: "123",
            created_at: "2026-12-01T00:00:00Z",
            status: "done",
            review: Some("pass"),
        },
    );
    let plan = json!({"areas": [{"kind": "code", "title": "Fix", "files": ["src/a.rs"]}]});
    call(&base, Method::PUT, "runs/run-801/plan", plan).await;
    let after_plan = checks(&posted).await;
    assert_eq!(
        after_plan.last().map(|check| check.0.as_str()),
        Some("FidesLayer: not covered")
    );
    // Marking the uncovered area not applicable changes the coverage, so the check must be posted again.
    let reason = json!({"reason": "Docs only: no check applies."});
    call(
        &base,
        Method::POST,
        "runs/run-801/plan/areas/area-1/not-applicable",
        reason,
    )
    .await;
    let after_area = checks(&posted).await;
    assert_eq!(after_area.len(), after_plan.len() + 1);
    assert_eq!(
        after_area.last().map(|check| check.0.as_str()),
        Some("FidesLayer: approved")
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn a_saved_plan_publishes_the_check_once_more() {
    let (posted, base, state) = start().await;
    send(
        &base,
        Method::PUT,
        SYSTEM_ID,
        json!({"repository": "owner/name"}),
    )
    .await;
    seed_flow(&state, "flow-802", SYSTEM_ID);
    seed_run(
        &state,
        &RunSeed {
            id: "run-802",
            flow_id: "flow-802",
            repository_id: "123",
            created_at: "2026-12-01T00:00:00Z",
            status: "done",
            review: Some("pass"),
        },
    );
    let before = checks(&posted).await;
    let plan = json!({"areas": [{"kind": "code", "title": "Fix", "files": ["src/b.rs"]}]});
    call(&base, Method::PUT, "runs/run-802/plan", plan).await;
    let after = checks(&posted).await;
    assert_eq!(after.len(), before.len() + 1);
    assert_eq!(
        after.last().map(|check| check.0.as_str()),
        Some("FidesLayer: not covered")
    );
}
