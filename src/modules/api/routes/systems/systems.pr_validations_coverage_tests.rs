use super::super::pr_validations_seed::{seed_flow, seed_run, RunSeed};
use super::super::pr_validations_test_support::{fixture, get, link, SHA, SYSTEM_ID};
use crate::modules::api::service::runs_lifecycle_service::runs_plan_store::save_plan;
use crate::modules::api::service::{ChangeKind, PlanArea, PlanDecision, PlanStatus, RunPlan};
use serde_json::Value;

fn area(id: &str, flow: Option<&str>, decision: PlanDecision) -> PlanArea {
    PlanArea {
        id: id.to_string(),
        kind: ChangeKind::Code,
        title: id.to_string(),
        files: vec![format!("{id}.rs")],
        flow_id: flow.map(str::to_string),
        flow_name: flow.map(str::to_string),
        decision,
        not_applicable_reason: None,
        proposed_flow: None,
    }
}

/// Seeds an approved Run of `flow-a` with a plan of `areas`, and returns the verdict body.
async fn verdict_with_plan(areas: Vec<PlanArea>) -> Value {
    let (state, base) = fixture().await;
    link(&base, SYSTEM_ID, "123", "owner/name").await;
    seed_flow(&state, "flow-a", SYSTEM_ID);
    let run = RunSeed {
        id: "run-1",
        flow_id: "flow-a",
        repository_id: "123",
        created_at: super::OLD,
        status: "done",
        review: Some("pass"),
    };
    seed_run(&state, &run);
    let plan = RunPlan {
        status: PlanStatus::Approved,
        approved_by_kind: None,
        created_at: super::OLD.to_string(),
        areas,
    };
    state
        .with_db(|db| save_plan(db, "run-1", &plan, super::OLD))
        .expect("plan");
    get(&base, SYSTEM_ID, "gha-main", &format!("?sha={SHA}"))
        .await
        .1
}

#[tokio::test(flavor = "multi_thread")]
async fn every_area_checked_keeps_the_approval() {
    let body = verdict_with_plan(vec![area("a", Some("flow-a"), PlanDecision::Covered)]).await;
    assert_eq!(body["status"], "approved");
    assert_eq!(body["coverage_complete"], true);
    assert_eq!(body["coverage"][0]["status"], "checked");
}

#[tokio::test(flavor = "multi_thread")]
async fn an_uncovered_area_makes_the_verdict_not_covered() {
    let areas = vec![
        area("a", Some("flow-a"), PlanDecision::Covered),
        area("mail", None, PlanDecision::Uncovered),
    ];
    let body = verdict_with_plan(areas).await;
    assert_eq!(body["status"], "not_covered");
    assert_eq!(body["coverage_complete"], false);
    assert_eq!(body["coverage"][1]["status"], "not_checked");
}

#[tokio::test(flavor = "multi_thread")]
async fn a_covering_flow_without_a_run_and_a_not_applicable_area() {
    let areas = vec![
        area("a", Some("flow-a"), PlanDecision::Covered),
        area("img", Some("flow-b"), PlanDecision::Covered),
        area("docs", None, PlanDecision::NotApplicable),
    ];
    let body = verdict_with_plan(areas).await;
    assert_eq!(body["status"], "not_covered");
    assert_eq!(body["coverage"][2]["status"], "not_applicable");
}
