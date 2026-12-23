//! Verdicts above the search limit that Runs and records decide, in a System that links 21 GitHub repositories.
use super::above_limit_support::{
    many_repositories, passing_run, record, soft_delete, switch_on, verdict,
};
use crate::modules::api::service_tests::pr_validations_test_support::SYSTEM_ID;

#[tokio::test(flavor = "multi_thread")]
async fn one_run_in_the_only_gate_on_repository_gives_its_verdict() {
    let state = many_repositories().await;
    passing_run(&state, "run-one", "9001", SYSTEM_ID);
    assert_eq!(verdict(&state).await, "run-one");
}

#[tokio::test(flavor = "multi_thread")]
async fn a_gate_off_run_does_not_answer_while_a_gate_on_repository_is_unchecked() {
    let state = many_repositories().await;
    passing_run(&state, "run-off", "9005", SYSTEM_ID);
    assert!(verdict(&state).await.contains("repository_id is required"));
}

#[tokio::test(flavor = "multi_thread")]
async fn a_run_does_not_approve_the_system_while_a_gate_on_repository_has_no_record() {
    let state = many_repositories().await;
    passing_run(&state, "run-api", "9005", SYSTEM_ID);
    passing_run(&state, "run-web", "9006", SYSTEM_ID);
    switch_on(&state);
    record(&state, "9007");
    assert!(verdict(&state).await.contains("repository_id is required"));
}

#[tokio::test(flavor = "multi_thread")]
async fn a_gate_on_repository_with_no_record_fails_closed_with_a_gate_off_run() {
    let state = many_repositories().await;
    passing_run(&state, "run-off", "9002", SYSTEM_ID);
    assert!(verdict(&state).await.contains("repository_id is required"));
}

#[tokio::test(flavor = "multi_thread")]
async fn runs_in_two_repositories_still_need_the_repository_id() {
    let state = many_repositories().await;
    passing_run(&state, "run-api", "9001", SYSTEM_ID);
    passing_run(&state, "run-web", "9002", SYSTEM_ID);
    assert!(verdict(&state)
        .await
        .contains("more than one linked repository"));
}

#[tokio::test(flavor = "multi_thread")]
async fn a_run_and_a_record_in_two_repositories_need_the_repository_id() {
    let state = many_repositories().await;
    passing_run(&state, "run-api", "9001", SYSTEM_ID);
    switch_on(&state);
    record(&state, "9002");
    assert!(verdict(&state)
        .await
        .contains("more than one linked repository"));
}

#[tokio::test(flavor = "multi_thread")]
async fn a_record_alone_still_needs_the_repository_id() {
    let state = many_repositories().await;
    switch_on(&state);
    record(&state, "9003");
    assert!(verdict(&state).await.contains("repository_id is required"));
}

#[tokio::test(flavor = "multi_thread")]
async fn a_run_and_a_record_in_one_repository_give_the_run_verdict() {
    let state = many_repositories().await;
    passing_run(&state, "run-both", "9001", SYSTEM_ID);
    switch_on(&state);
    record(&state, "9001");
    assert_eq!(verdict(&state).await, "run-both");
}

#[tokio::test(flavor = "multi_thread")]
async fn a_record_that_the_switch_turned_off_does_not_count() {
    let state = many_repositories().await;
    passing_run(&state, "run-a", "9001", SYSTEM_ID);
    record(&state, "9002");
    assert_eq!(verdict(&state).await, "run-a");
}

#[tokio::test(flavor = "multi_thread")]
async fn a_deleted_run_and_a_run_of_another_system_do_not_decide() {
    let state = many_repositories().await;
    passing_run(&state, "run-own", "9001", SYSTEM_ID);
    passing_run(&state, "run-gone", "9002", SYSTEM_ID);
    soft_delete(&state, "run-gone");
    passing_run(&state, "run-foreign", "9003", "system-other");
    assert_eq!(verdict(&state).await, "run-own");
}
