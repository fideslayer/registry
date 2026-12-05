use super::{
    seed_flow, seed_flow_run, seed_run, setup, verdict, FIRST, OLD_SHA, OTHER_SHA, SECOND,
};
use crate::modules::api::service::systems_service::pr_validations::service::Lookup;

const OTHER_SYSTEM_ID: &str = "00000000-0000-0000-0000-000000000099";

#[tokio::test(flavor = "multi_thread")]
async fn other_systems_newer_commit_does_not_block_carry_over() {
    let (state, _base) = setup().await;
    seed_run(&state, "run-a", OTHER_SHA, FIRST, "done", Some("pass"));
    seed_flow(&state, "flow-other", OTHER_SYSTEM_ID);
    // A newer failed Run on OLD_SHA, another commit of PR 7, from another System's Flow.
    seed_flow_run(
        &state,
        "flow-other",
        "run-x",
        OLD_SHA,
        SECOND,
        "failed",
        None,
    );
    let found = verdict(&state).await;
    assert!(matches!(&found, Lookup::Found(validation) if validation.run_id == "run-a"));
}
