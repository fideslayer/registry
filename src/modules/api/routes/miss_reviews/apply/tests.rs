use serde_json::json;

use super::{apply::apply, build::build, facts, rerun::rerun, store};
use crate::modules::api::service::miss_types::CreateMissReviewRequest;
use crate::modules::api::service::{AppState, ApiError, ChangeKind};
use crate::modules::api::service_tests::pr_validations_test_support::{fixture, SYSTEM_ID};

const SHA: &str = "0123456789abcdef0123456789abcdef01234567";

/// Inserts an untagged Flow and one Go Run on pull request 263.
fn seed(state: &AppState) {
    let flow = json!({"id": "gates", "system_id": SYSTEM_ID, "name": "gates", "created_at": "2026-11-01"});
    let run = json!({"id": "run-a", "flow_id": "gates", "status": "done", "review_decision": "pass", "created_at": "2026-11-02T00:00:00Z"});
    state.with_db(|db| {
        db.execute("INSERT INTO flows (id, data, created_at) VALUES ('gates', $1, '2026-11-01')", &[&flow.to_string()])?;
        db.execute(
            "INSERT INTO runs (id, flow_id, data, created_at, github_repository_id, github_repository, github_pr_number, github_head_sha) VALUES ('run-a', 'gates', $1, '2026-11-02', '42', 'o/n', 263, $2)",
            &[&run.to_string(), &SHA],
        )?;
        Ok(())
    }).expect("seed");
}

fn report(state: &AppState) -> String {
    let (runs, flows) = facts::load(state, SYSTEM_ID).unwrap();
    let request = CreateMissReviewRequest {
        area_kind: ChangeKind::Email,
        description: "Gmail auto-links in the invite email".to_string(),
        pr_number: Some(263),
        head_sha: None,
    };
    let report = build(SYSTEM_ID, request, &runs, &flows);
    store::save(state, &report).unwrap();
    report.id
}

#[tokio::test(flavor = "multi_thread")]
async fn rerun_needs_a_flow_then_apply_add_flow_makes_it_start_one_run() {
    let (state, _) = fixture().await;
    seed(&state);
    let id = report(&state);
    let early = rerun(&state, SYSTEM_ID, &id).await;
    assert!(matches!(early, Err(ApiError::Conflict(_))));
    let applied = apply(&state, SYSTEM_ID, &id, "add_flow").unwrap();
    assert!(applied.actions[0].detail.contains("drafted"));
    assert_eq!(apply(&state, SYSTEM_ID, &id, "add_flow").unwrap(), applied);
    let started = rerun(&state, SYSTEM_ID, &id).await.unwrap().started;
    assert_eq!((started.len(), started[0].pr_number), (1, 263));
    assert!(matches!(apply(&state, SYSTEM_ID, &id, "nope"), Err(ApiError::NotFound(_))));
}

#[tokio::test(flavor = "multi_thread")]
async fn rule_actions_record_a_system_rule() {
    let (state, _) = fixture().await;
    seed(&state);
    let mut stored = store::load(&state, SYSTEM_ID, &report(&state)).unwrap();
    stored.actions[0].kind = crate::modules::api::service::miss_cause::ImprovementKind::PlanRule;
    stored.actions[0].id = "plan_rule".to_string();
    store::save(&state, &stored).unwrap();
    apply(&state, SYSTEM_ID, &stored.id, "plan_rule").unwrap();
    let rows = state.with_db(|db| Ok(db.query("SELECT rule_kind FROM system_rules", &[])?)).unwrap();
    assert_eq!(rows.len(), 1);
}
