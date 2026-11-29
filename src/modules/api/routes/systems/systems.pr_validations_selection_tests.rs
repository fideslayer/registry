use super::pr_validations_seed::{seed_flow, seed_run, RunSeed};
use super::pr_validations_test_support::{fixture, get, link, OTHER_SYSTEM_ID, SHA, SYSTEM_ID};
use reqwest::StatusCode;
use serde_json::json;

const OLD: &str = "2026-11-01T00:00:00Z";
const NEW: &str = "2026-11-02T00:00:00Z";

#[tokio::test(flavor = "multi_thread")]
async fn latest_run_of_the_system_decides() {
    let (state, base) = fixture().await;
    link(&base, SYSTEM_ID, "123", "owner/name").await;
    seed_flow(&state, "flow-checkout", SYSTEM_ID);
    let old = RunSeed {
        id: "run-old",
        flow_id: "flow-checkout",
        repository_id: "123",
        created_at: OLD,
        status: "failed",
        review: None,
    };
    let new = RunSeed {
        id: "run-new",
        created_at: NEW,
        status: "done",
        review: Some("pass"),
        ..old
    };
    seed_run(&state, &old);
    seed_run(&state, &new);
    let (_, body) = get(&base, SYSTEM_ID, "gha-main", &format!("?sha={SHA}")).await;
    assert_eq!(body["run_id"], "run-new");
    assert_eq!(body["status"], "approved");
}

#[tokio::test(flavor = "multi_thread")]
async fn other_system_run_on_same_repository_never_passes_the_gate() {
    let (state, base) = fixture().await;
    link(&base, SYSTEM_ID, "123", "owner/name").await;
    link(&base, OTHER_SYSTEM_ID, "123", "owner/name").await;
    seed_flow(&state, "flow-billing", OTHER_SYSTEM_ID);
    let run = RunSeed {
        id: "run-billing",
        flow_id: "flow-billing",
        repository_id: "123",
        created_at: OLD,
        status: "done",
        review: Some("pass"),
    };
    seed_run(&state, &run);
    let (status, body) = get(&base, SYSTEM_ID, "gha-main", &format!("?sha={SHA}")).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert_eq!(body, json!({"reason": "no_run"}));
}
