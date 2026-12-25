use super::*;
use crate::modules::api::service::runs_lifecycle_service::runs_plan_store::save_plan;

include!("../token_attribute_profile/test_settings.rs");

/// A state that holds the test System, its Flow and the Run `run-1` without a plan.
fn state_with_run() -> AppState {
    let settings = token_profile_test_settings(
        std::env::temp_dir().join("fideslayer-run-plan-artifacts"),
        "http://127.0.0.1:9".to_string(),
    );
    let state = AppState::new(settings).expect("app state created");
    save_system_for_test(
        &state,
        &System {
            id: "00000000-0000-0000-0000-000000000001".into(),
            name: "Checkout".into(),
            workspace_id: "workspace-main".into(),
            pr_gate_approval: PrGateApproval::default(),
            approval_scope: ApprovalScope::default(),
            pr_gate_enforcement: true,
        },
    )
    .expect("system saved");
    {
        let mut db = state.lock_db().expect("db lock");
        save_flow_for_test(&mut db, &flow_for_test()).expect("flow saved");
        save_run_for_test(&mut db, &stored_run_for_test()).expect("run saved");
    }
    state
}

#[test]
/// Loading the plan of a 100-area Run returns every area.
fn evidence_run_loads_every_area_of_a_large_plan() {
    let mut plan = super::super::runs_tests::plan_test_support::one_area_plan();
    let area = plan.areas[0].clone();
    plan.areas = (0..100)
        .map(|index| PlanArea {
            id: format!("area-{index}"),
            ..area.clone()
        })
        .collect();
    let state = state_with_run();
    save_plan(
        &mut state.lock_db().expect("db lock"),
        "run-1",
        &plan,
        "2026-12-17T00:00:00Z",
    )
    .expect("plan saved");
    let run = EvidenceRun::load(&state, stored_run_for_test().run).expect("evidence run");
    let json = serde_json::to_value(run).expect("serializes");
    assert_eq!(json["plan"]["areas"].as_array().map(Vec::len), Some(100));
}

#[test]
/// `run.plan` is absent, not null, while no plan is saved.
fn evidence_run_omits_the_plan_until_one_is_saved() {
    let state = state_with_run();
    let run = EvidenceRun::load(&state, stored_run_for_test().run).expect("evidence run");
    let json = serde_json::to_value(run).expect("serializes");
    assert!(json.get("plan").is_none());
}

#[test]
/// A stored plan that does not decode is our fault, not a bad request.
fn evidence_run_reports_a_corrupt_stored_plan_as_stored_data() {
    let state = state_with_run();
    state
        .lock_db()
        .expect("db lock")
        .execute(
            "INSERT INTO run_plans (run_id, plan, updated_at) VALUES ('run-1', '{', '2026-12-17T00:00:00Z')",
            &[],
        )
        .expect("row inserted");
    let error = EvidenceRun::load(&state, stored_run_for_test().run).expect_err("corrupt plan");
    assert!(matches!(error, ApiError::StoredData(_)), "{error:?}");
}
