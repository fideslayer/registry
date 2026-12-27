//! Creating, planning and ending a Run publish the check of its commit.
use std::sync::Arc;

use axum::{Json, Router};
use reqwest::Method;
use serde_json::{json, Value};

use super::run_publish_support::{area, linked_run, request, titles};
use crate::modules::api::service::{load_run, save_run, AppState, RunStatus};
use crate::modules::api::service_tests::pr_validations_test_support::{SHA, SYSTEM_ID};

#[tokio::test(flavor = "multi_thread")]
async fn create_plan_area_change_and_failed_remote_start_each_publish() {
    let (posted, _state, base, run_id) = linked_run().await;
    let mut expected = vec!["FidesLayer: no run", "FidesLayer: planning"];
    assert_eq!(titles(&posted).await, expected);
    let plan = json!({"areas": [area("a", Some("flow-a")), area("mail", None)]});
    request(Method::PUT, format!("{base}/runs/{run_id}/plan"), plan).await;
    expected.push("FidesLayer: not covered");
    assert_eq!(titles(&posted).await, expected);
    let url = format!("{base}/runs/{run_id}/plan/areas/area-2/not-applicable");
    request(Method::POST, url, json!({"reason": "No mail is sent"})).await;
    expected.push("FidesLayer: running");
    assert_eq!(titles(&posted).await, expected);
    // Nothing listens at the manager address of the fixture, so the start fails.
    let body = json!({"execution_target": "remote"});
    request(Method::POST, format!("{base}/runs/{run_id}/execute"), body).await;
    expected.push("FidesLayer: failed");
    assert_eq!(titles(&posted).await, expected);
}

#[tokio::test(flavor = "multi_thread")]
async fn a_failure_that_the_manager_reports_publishes_once() {
    let (posted, state, _base, run_id) = linked_run().await;
    let mut expected = vec!["FidesLayer: no run", "FidesLayer: planning"];
    assert_eq!(titles(&posted).await, expected);
    state
        .with_db(|db| {
            let mut stored = load_run(db, &run_id)?.expect("stored run");
            stored.run.status = RunStatus::Running;
            save_run(db, &stored)
        })
        .expect("running");
    let router = Router::new()
        .fallback(|| async { Json(json!({"last_result": {"container": {"exit_code": 1}}})) });
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let registry = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    // The Run list asks the manager for the status of the active Run.
    let runs = format!("http://{}/api/v1/runs", registry.local_addr().unwrap());
    let mut settings = state.settings.clone();
    settings.manager_base_url = format!("http://{}", listener.local_addr().unwrap());
    tokio::spawn(async move { axum::serve(listener, router).await.unwrap() });
    let managed = Arc::new(AppState::new(settings).expect("state"));
    let router = crate::modules::api::routes::router::build_router(managed);
    tokio::spawn(async move { axum::serve(registry, router).await.unwrap() });
    request(Method::GET, runs.clone(), Value::Null).await;
    expected.push("FidesLayer: failed");
    assert_eq!(titles(&posted).await, expected);
    // The Run is no longer active, so the next refresh publishes nothing.
    request(Method::GET, runs, Value::Null).await;
    assert_eq!(titles(&posted).await, expected);
}

#[tokio::test(flavor = "multi_thread")]
async fn missing_runs_publish_once_for_all_started_runs() {
    let (posted, _state, base, run_id) = linked_run().await;
    let areas = [("a", "flow-a"), ("b", "flow-b"), ("c", "flow-c")];
    let areas: Vec<Value> = areas
        .iter()
        .map(|(title, flow)| area(title, Some(flow)))
        .collect();
    let plan = json!({"areas": areas});
    request(Method::PUT, format!("{base}/runs/{run_id}/plan"), plan).await;
    let before = titles(&posted).await.len();
    let url = format!("{base}/systems/{SYSTEM_ID}/pr-validations/missing-runs?sha={SHA}");
    request(Method::POST, url, Value::Null).await;
    assert_eq!(titles(&posted).await.len(), before + 1);
}
