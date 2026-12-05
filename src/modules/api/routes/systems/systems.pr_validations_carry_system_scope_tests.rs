use super::{
    seed_flow, seed_flow_run, seed_run, setup, verdict, FIRST, OLD_SHA, OTHER_SHA, SECOND,
};
use crate::modules::api::service::systems_service::pr_validations::service::Lookup;
use crate::modules::api::service::AppState;

const OTHER_SYSTEM_ID: &str = "00000000-0000-0000-0000-000000000099";

/// Seeds this System's approved Run on `OTHER_SHA`, then another System's newer Run on `OLD_SHA`.
fn seed_other_system_newer_run(state: &AppState, status: &str, review: Option<&str>) {
    seed_run(state, "run-a", OTHER_SHA, FIRST, "done", Some("pass"));
    seed_flow(state, "flow-other", OTHER_SYSTEM_ID);
    seed_flow_run(
        state,
        "flow-other",
        "run-x",
        OLD_SHA,
        SECOND,
        status,
        review,
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn other_systems_newer_commit_does_not_block_carry_over() {
    let (state, _base) = setup().await;
    seed_other_system_newer_run(&state, "failed", None);
    let found = verdict(&state).await;
    assert!(matches!(&found, Lookup::Found(validation) if validation.run_id == "run-a"));
}

#[tokio::test(flavor = "multi_thread")]
async fn other_systems_newer_approved_commit_does_not_replace_this_systems_approval() {
    let (state, _base) = setup().await;
    seed_other_system_newer_run(&state, "done", Some("pass"));
    let found = verdict(&state).await;
    assert!(matches!(&found, Lookup::Found(validation) if validation.run_id == "run-a"));
}
