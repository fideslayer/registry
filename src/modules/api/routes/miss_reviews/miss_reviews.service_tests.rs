use serde_json::json;

use super::{build::build, facts, store};
use crate::modules::api::service::miss_cause::MissCause;
use crate::modules::api::service::miss_types::CreateMissReviewRequest;
use crate::modules::api::service::{AppState, ChangeKind};
use crate::modules::api::service_tests::pr_validations_test_support::{fixture, SYSTEM_ID};

/// Inserts a Flow of the System, tagged with the given tags.
fn flow(state: &AppState, id: &str, tags: &[&str]) {
    let data = json!({"id": id, "system_id": SYSTEM_ID, "name": id, "created_at": "2026-11-01T00:00:00Z", "tags": tags});
    let data = data.to_string();
    state.with_db(|db| {
        db.execute("INSERT INTO flows (id, data, created_at) VALUES ($1, $2, '2026-11-01')", &[&id, &data])?;
        Ok(())
    }).expect("flow");
}

/// Inserts a Go Run with the given step evidence and strength.
fn go_run(state: &AppState, id: &str, flow_id: &str, evidence: &[&str], strength: &str) {
    let steps = json!([{"key": "s", "status": "passed", "evidence": evidence}]);
    let data = json!({"id": id, "flow_id": flow_id, "status": "done", "review_decision": "pass", "created_at": "2026-11-02T00:00:00Z", "steps": steps, "evidence_strength": strength}).to_string();
    state.with_db(|db| {
        db.execute("INSERT INTO runs (id, flow_id, data, created_at, github_pr_number, github_head_sha) VALUES ($1, $2, $3, '2026-11-02T00:00:00Z', 263, NULL)", &[&id, &flow_id, &data])?;
        Ok(())
    }).expect("run");
}

fn request() -> CreateMissReviewRequest {
    CreateMissReviewRequest {
        area_kind: ChangeKind::Email,
        description: "Gmail auto-links in the invite email".to_string(),
        pr_number: Some(263),
        head_sha: None,
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn report_names_the_run_the_cause_and_the_fix_and_survives_storage() {
    let (state, _) = fixture().await;
    flow(&state, "gates", &[]);
    go_run(&state, "run-a", "gates", &["shot.png"], "standard");
    let (runs, flows) = facts::load(&state, SYSTEM_ID).unwrap();
    let report = build(SYSTEM_ID, request(), &runs, &flows);
    assert_eq!(report.cause, MissCause::NoFlow);
    assert_eq!(report.affected_runs[0].run_id, "run-a");
    assert_eq!(report.since.as_deref(), Some("2026-11-02T00:00:00Z"));
    assert_eq!(report.actions[0].id, "add_flow");
    store::save(&state, &report).unwrap();
    assert_eq!(store::load(&state, SYSTEM_ID, &report.id).unwrap(), report);
    assert_eq!(store::list(&state, SYSTEM_ID).unwrap().len(), 1);
}

#[tokio::test(flavor = "multi_thread")]
async fn tagged_flow_and_weak_or_missing_evidence_pick_other_causes() {
    let (state, _) = fixture().await;
    flow(&state, "mail", &["email"]);
    go_run(&state, "run-b", "mail", &[], "weaker");
    let (runs, flows) = facts::load(&state, SYSTEM_ID).unwrap();
    let report = build(SYSTEM_ID, request(), &runs, &flows);
    // No plan: a tagged Flow exists, so the plan skipped the area.
    assert_eq!(report.cause, MissCause::PlanSkippedArea);
    assert_eq!(report.actions[0].id, "plan_rule");
}
