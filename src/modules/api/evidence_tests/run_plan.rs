use super::run_plan_support::{evidence_json, plan_with_areas, seeded_state};
use super::*;

#[test]
/// The evidence Run carries the plan saved for it.
fn evidence_run_carries_the_saved_plan() {
    let json = evidence_json(Some(plan_with_areas(1)), "saved");
    assert_eq!(json["run"]["id"], "run-1");
    assert_eq!(json["run"]["plan"]["areas"][0]["decision"], "covered");
}

#[test]
/// The evidence Run has no plan key while no plan is saved.
fn evidence_run_has_no_plan_key_without_a_saved_plan() {
    let json = evidence_json(None, "none");
    assert_eq!(json["run"]["id"], "run-1");
    assert!(json["run"].get("plan").is_none());
}

#[test]
/// A plan with 120 areas comes back whole in the evidence Run.
fn evidence_run_returns_every_area_of_a_large_plan() {
    let json = evidence_json(Some(plan_with_areas(120)), "large");
    assert_eq!(
        json["run"]["plan"]["areas"].as_array().map(Vec::len),
        Some(120)
    );
}

#[test]
/// Loading the plan of a 100-area Run makes one database call, not one per area.
fn evidence_run_loads_a_large_plan_in_one_database_call() {
    let state = seeded_state(
        "http://127.0.0.1:9".to_string(),
        "one-call",
        Some(plan_with_areas(100)),
    );
    let before = AppState::with_db_calls_on_this_thread();
    let run = evidence_run(&state, stored_run_for_test().run).expect("evidence run");
    assert_eq!(AppState::with_db_calls_on_this_thread() - before, 1);
    assert_eq!(run.plan.map(|plan| plan.areas.len()), Some(100));
}
