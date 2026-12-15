use super::{
    seed_flow, seed_flow_run, seed_run, setup, verdict, FIRST, OLD_SHA, OTHER_SHA, SECOND,
};
use crate::modules::api::service::systems_service::pr_validations::service::Lookup;
use crate::modules::api::service::AppState;

const OTHER_SYSTEM_ID: &str = "00000000-0000-0000-0000-000000000099";
const EARLIER: &str = "2026-10-31T00:00:00Z";

/// Seeds this System's approved Run on `OTHER_SHA` at `FIRST`, then another System's Run on
/// `OLD_SHA` with the given time, status and review.
fn seed_other_system_run(state: &AppState, created_at: &str, status: &str, review: Option<&str>) {
    seed_run(state, "run-a", OTHER_SHA, FIRST, "done", Some("pass"));
    seed_flow(state, "flow-other", OTHER_SYSTEM_ID);
    seed_flow_run(
        state,
        "flow-other",
        "run-x",
        OLD_SHA,
        created_at,
        status,
        review,
    );
}

/// Looks up the new commit and asserts that this System's `run-a` approval carried over.
async fn assert_this_systems_approval_carries_over(state: &AppState) {
    let found = verdict(state).await;
    assert!(matches!(&found, Lookup::Found(validation) if validation.run_id == "run-a"));
}

#[tokio::test(flavor = "multi_thread")]
async fn other_systems_newer_commit_does_not_block_carry_over() {
    let (state, _base) = setup().await;
    seed_other_system_run(&state, SECOND, "failed", None);
    assert_this_systems_approval_carries_over(&state).await;
}

#[tokio::test(flavor = "multi_thread")]
async fn other_systems_newer_approved_commit_does_not_replace_this_systems_approval() {
    let (state, _base) = setup().await;
    seed_other_system_run(&state, SECOND, "done", Some("pass"));
    assert_this_systems_approval_carries_over(&state).await;
}

#[tokio::test(flavor = "multi_thread")]
async fn other_systems_newer_pending_commit_does_not_block_carry_over() {
    let (state, _base) = setup().await;
    seed_other_system_run(&state, SECOND, "running", None);
    assert_this_systems_approval_carries_over(&state).await;
}

#[tokio::test(flavor = "multi_thread")]
async fn other_systems_older_commit_does_not_change_carry_over() {
    let (state, _base) = setup().await;
    seed_other_system_run(&state, EARLIER, "failed", None);
    assert_this_systems_approval_carries_over(&state).await;
}

#[path = "systems.pr_validations_carry_not_applicable_tests.rs"]
mod not_applicable_tests;
