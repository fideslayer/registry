use super::super::system_delete_test_support::{fixture, SYSTEM_ID};
use reqwest::StatusCode;
use serde_json::json;

/// Seeds a Flow of the test System and one Run whose result is already stored.
fn seed_finished_run(state: &crate::modules::api::service::AppState) {
    let flow = json!({"id": "flow-1", "system_id": SYSTEM_ID, "name": "flow-1", "created_at": "2026-12-01T00:00:00Z"}).to_string();
    let run = json!({
        "id": "run-1", "flow_id": "flow-1", "status": "done", "created_at": "2026-12-01T00:00:00Z",
        "steps": [{"key": "s", "status": "passed", "evidence": ["e1"], "evidence_kinds": ["screenshot"]}]
    })
    .to_string();
    state
        .with_db(|db| {
            db.execute("INSERT INTO flows (id, data, created_at) VALUES ('flow-1', $1, '2026-12-01')", &[&flow])?;
            db.execute("INSERT INTO runs (id, flow_id, data, created_at) VALUES ('run-1', 'flow-1', $1, '2026-12-01')", &[&run])?;
            Ok(())
        })
        .expect("seed");
}

async fn put_plan(base: &str) -> StatusCode {
    let body = json!({"areas": [{"kind": "code", "title": "Area", "files": ["a.rs"], "flow_id": "flow-1"}]});
    reqwest::Client::new()
        .put(format!("{base}/runs/run-1/plan"))
        .bearer_auth("allowed")
        .json(&body)
        .send()
        .await
        .unwrap()
        .status()
}

#[tokio::test(flavor = "multi_thread")]
async fn a_plan_cannot_be_saved_after_the_run_has_a_result() {
    let (state, base) = fixture().await;
    seed_finished_run(&state);
    assert_eq!(put_plan(&base).await, StatusCode::CONFLICT);
}
