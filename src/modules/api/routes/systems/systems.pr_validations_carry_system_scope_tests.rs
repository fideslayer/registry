use super::super::super::pr_validations_seed::{seed_flow, seed_run as seed_flow_run, RunSeed};
use super::{seed_run, setup, verdict, FIRST, OTHER_SHA, SECOND};
use crate::modules::api::service::systems_service::pr_validations::service::Lookup;

const OTHER_SYSTEM_ID: &str = "00000000-0000-0000-0000-000000000099";

#[tokio::test(flavor = "multi_thread")]
async fn other_systems_newer_commit_does_not_block_carry_over() {
    let (state, _base) = setup().await;
    seed_run(&state, "run-a", OTHER_SHA, FIRST, "done", Some("pass"));
    seed_flow(&state, "flow-other", OTHER_SYSTEM_ID);
    // A newer failed Run on another commit of PR 7, from another System's Flow.
    let other = RunSeed {
        id: "run-x",
        flow_id: "flow-other",
        repository_id: "123",
        created_at: SECOND,
        status: "failed",
        review: None,
    };
    seed_flow_run(&state, &other);
    let found = verdict(&state).await;
    assert!(matches!(&found, Lookup::Found(validation) if validation.run_id == "run-a"));
}
