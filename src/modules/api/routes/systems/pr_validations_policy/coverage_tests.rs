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
        artifacts: Vec::new(),
        flow_name: flow.map(str::to_string),
        decision,
        not_applicable_reason: None,
        proposed_flow: None,
    }
}

/// One seeded Run: Flow, status, review decision and optional stored evidence strength.
struct Seeded(
    &'static str,
    &'static str,
    &'static str,
    Option<&'static str>,
    Option<&'static str>,
);

/// Seeds the Runs, saves `areas` as the plan of the first one, and returns the verdict body.
async fn verdict_with_runs(areas: Vec<PlanArea>, runs: &[Seeded]) -> Value {
    let (state, base) = fixture().await;
    link(&base, SYSTEM_ID, "123", "owner/name").await;
    for Seeded(id, flow, status, review, strength) in runs {
        seed_flow(&state, flow, SYSTEM_ID);
        let run = RunSeed {
            id,
            flow_id: flow,
            repository_id: "123",
            created_at: super::OLD,
            status,
            review: *review,
        };
        seed_run(&state, &run);
        if let Some(strength) = strength {
            let patch = format!(r#"{{"evidence_strength":"{strength}"}}"#);
            state
                .with_db(|db| {
                    db.execute(
                        "UPDATE runs SET data = (data::jsonb || $1::text::jsonb)::text WHERE id = $2",
                        &[&patch, id],
                    )?;
                    Ok(())
                })
                .expect("strength");
        }
    }
    let plan = RunPlan {
        status: PlanStatus::Approved,
        approved_by_kind: None,
        created_at: super::OLD.to_string(),
        areas,
    };
    state
        .with_db(|db| save_plan(db, runs[0].0, &plan, super::OLD))
        .expect("plan");
    get(&base, SYSTEM_ID, "gha-main", &format!("?sha={SHA}"))
        .await
        .1
}

/// Seeds one approved Run of `flow-a` with a plan of `areas`, and returns the verdict body.
async fn verdict_with_plan(areas: Vec<PlanArea>) -> Value {
    verdict_with_runs(
        areas,
        &[Seeded("run-1", "flow-a", "done", Some("pass"), None)],
    )
    .await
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

#[tokio::test(flavor = "multi_thread")]
async fn weaker_evidence_only_is_not_covered() {
    let areas = vec![area("a", Some("flow-a"), PlanDecision::Covered)];
    let runs = [Seeded(
        "run-1",
        "flow-a",
        "done",
        Some("pass"),
        Some("weaker"),
    )];
    let body = verdict_with_runs(areas, &runs).await;
    assert_eq!(body["status"], "not_covered");
    assert_eq!(body["coverage_complete"], false);
    assert_eq!(body["coverage"][0]["status"], "not_checked");
    assert_eq!(body["coverage"][0]["evidence_strength"], "weaker");
}

#[tokio::test(flavor = "multi_thread")]
async fn failed_and_rejected_runs_beat_not_covered() {
    let areas = || {
        vec![
            area("a", Some("flow-a"), PlanDecision::Covered),
            area("mail", None, PlanDecision::Uncovered),
        ]
    };
    let failed = [Seeded("run-1", "flow-a", "failed", None, None)];
    assert_eq!(
        verdict_with_runs(areas(), &failed).await["status"],
        "failed"
    );
    let rejected = [Seeded("run-1", "flow-a", "done", Some("block"), None)];
    assert_eq!(
        verdict_with_runs(areas(), &rejected).await["status"],
        "rejected"
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn failed_beats_rejected() {
    let areas = vec![
        area("a", Some("flow-a"), PlanDecision::Covered),
        area("b", Some("flow-b"), PlanDecision::Covered),
    ];
    let runs = [
        Seeded("run-1", "flow-a", "done", Some("block"), None),
        Seeded("run-2", "flow-b", "failed", None, None),
    ];
    assert_eq!(verdict_with_runs(areas, &runs).await["status"], "failed");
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
