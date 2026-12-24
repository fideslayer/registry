use super::pr_validations_seed::{seed_flow, seed_run, RunSeed};
use super::pr_validations_test_support::{fixture, link, SYSTEM_ID};
use crate::modules::api::service::github_app_pending_check::pending_check;
use serde_json::json;

#[tokio::test(flavor = "multi_thread")]
async fn a_plan_on_one_run_covers_the_title_of_a_newer_run_of_the_commit() {
    let (state, base) = fixture().await;
    link(&base, SYSTEM_ID, "123", "owner/name").await;
    let progress = |run_id: &str| {
        let check = pending_check(&state, run_id).expect("lookup");
        check.expect("check").progress
    };
    let seed = |id: &str, flow_id: &str, created_at: &str| {
        let run = RunSeed {
            id,
            flow_id,
            repository_id: "123",
            created_at,
            status: "ready",
            review: None,
        };
        seed_run(&state, &run);
    };
    seed_flow(&state, "flow-a", SYSTEM_ID);
    seed_flow(&state, "flow-b", SYSTEM_ID);
    seed("run-a", "flow-a", "2026-12-01T00:00:00Z");
    let area = |flow: &str| json!({"kind": "code", "title": flow, "files": [format!("{flow}.rs")], "flow_id": flow});
    let plan = json!({"areas": [area("flow-a"), area("flow-b")]});
    let response = reqwest::Client::new()
        .put(format!("{base}/runs/run-a/plan"))
        .bearer_auth("allowed")
        .json(&plan)
        .send()
        .await
        .expect("plan request");
    assert_eq!(response.status(), reqwest::StatusCode::OK);
    seed("run-b", "flow-b", "2026-12-02T00:00:00Z");
    assert_eq!(progress("run-b"), Some("running"));
}
