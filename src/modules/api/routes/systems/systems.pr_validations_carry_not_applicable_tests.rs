use super::super::{seed_run, setup, verdict, OLD_SHA, OTHER_SHA};
use crate::modules::api::service::{
    systems_repository::set_dismiss_stale_approvals,
    systems_service::pr_validations::service::Lookup, AppState,
};
use crate::modules::api::service_tests::pr_validations_test_support::SYSTEM_ID;

const RECORDED_AT: &str = "2026-11-02T00:00:00Z";
const FAR_FUTURE: &str = "2099-01-01T00:00:00Z";
const REASON: &str = "docs only";

/// Stores a "not applicable" record of PR 7 for one commit, as the HTTP route would.
fn record_not_applicable(state: &AppState, sha: &str) {
    state
        .with_db(|db| {
            db.execute(
                "INSERT INTO pr_not_applicable_records (repository_id, pr_number, head_sha, system_id, reason, recorded_by, recorded_at) VALUES ('123', 7, $1, $2, $3, 'auth0|editor', $4)",
                &[&sha, &SYSTEM_ID, &REASON, &RECORDED_AT],
            )?;
            Ok(())
        })
        .expect("record");
}

/// Turns the workspace switch of the test Systems on or off.
fn set_switch(state: &AppState, on: bool) {
    state
        .with_db(|db| {
            db.execute(
                "INSERT INTO workspace_validation_settings (workspace_id, allow_not_applicable_validation, updated_by, updated_at) VALUES ('workspace-main', $1, 'auth0|owner', $2) ON CONFLICT (workspace_id) DO UPDATE SET allow_not_applicable_validation = EXCLUDED.allow_not_applicable_validation",
                &[&on, &RECORDED_AT],
            )?;
            Ok(())
        })
        .expect("switch");
}

#[tokio::test(flavor = "multi_thread")]
async fn record_of_earlier_commit_passes_the_new_commit() {
    let (state, _base) = setup().await;
    set_switch(&state, true);
    record_not_applicable(&state, OLD_SHA);
    assert!(matches!(verdict(&state).await, Lookup::NotApplicable(reason) if reason == REASON));
}

#[tokio::test(flavor = "multi_thread")]
async fn newer_failed_run_blocks_the_earlier_record() {
    let (state, _base) = setup().await;
    set_switch(&state, true);
    record_not_applicable(&state, OLD_SHA);
    seed_run(&state, "run-b", OTHER_SHA, FAR_FUTURE, "failed", None);
    assert!(matches!(verdict(&state).await, Lookup::NoRun));
}

#[tokio::test(flavor = "multi_thread")]
async fn default_scope_system_does_not_carry_the_record() {
    let (state, _base) = setup().await;
    set_switch(&state, true);
    record_not_applicable(&state, OLD_SHA);
    set_dismiss_stale_approvals(&state, SYSTEM_ID, true).expect("setting");
    assert!(matches!(verdict(&state).await, Lookup::NoRun));
}

#[tokio::test(flavor = "multi_thread")]
async fn switch_off_does_not_carry_the_record() {
    let (state, _base) = setup().await;
    set_switch(&state, true);
    record_not_applicable(&state, OLD_SHA);
    set_switch(&state, false);
    assert!(matches!(verdict(&state).await, Lookup::NoRun));
}
