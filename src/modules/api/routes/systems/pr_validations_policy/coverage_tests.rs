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

/// Posts to the missing-runs endpoint as a workspace owner.
async fn start_missing(base: &str, query: &str) -> (reqwest::StatusCode, Value) {
    let url = format!("{base}/systems/{SYSTEM_ID}/pr-validations/missing-runs{query}");
    let response = reqwest::Client::new()
        .post(url)
        .bearer_auth("owner-token")
        .send()
        .await
        .unwrap();
    let status = response.status();
    (
        status,
        response.json::<Value>().await.unwrap_or(Value::Null),
    )
}

#[tokio::test(flavor = "multi_thread")]
async fn missing_runs_start_only_the_planned_flows_without_a_run() {
    let (state, base) = fixture().await;
    link(&base, SYSTEM_ID, "123", "owner/name").await;
    seed_flow(&state, "flow-a", SYSTEM_ID);
    seed_flow(&state, "flow-b", SYSTEM_ID);
    let run = RunSeed {
        id: "run-1",
        flow_id: "flow-a",
        repository_id: "123",
        created_at: super::OLD,
        status: "done",
        review: Some("pass"),
    };
    seed_run(&state, &run);
    let areas = vec![
        area("a", Some("flow-a"), PlanDecision::Covered),
        area("img", Some("flow-b"), PlanDecision::Covered),
    ];
    let plan = RunPlan {
        status: PlanStatus::Approved,
        approved_by_kind: None,
        created_at: super::OLD.to_string(),
        areas,
    };
    state
        .with_db(|db| save_plan(db, "run-1", &plan, super::OLD))
        .expect("plan");
    let (status, _) = start_missing(&base, "?sha=bad").await;
    assert_eq!(status, 400);
    let (status, body) = start_missing(&base, &format!("?sha={SHA}")).await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(body["started"].as_array().map(Vec::len), Some(1));
    assert_eq!(body["started"][0]["flow_id"], "flow-b");
    let (_, again) = start_missing(&base, &format!("?sha={SHA}")).await;
    assert_eq!(again["started"].as_array().map(Vec::len), Some(0));
}
