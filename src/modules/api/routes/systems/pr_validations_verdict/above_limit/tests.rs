//! Verdicts above the search limit that Runs and records decide, in a System that links 21 GitHub repositories.
use super::above_limit_support::{
    many_repositories, passing_run, record, soft_delete, switch_on, verdict,
};
use crate::modules::api::service_tests::pr_validations_test_support::SYSTEM_ID;

#[tokio::test(flavor = "multi_thread")]
async fn one_run_in_a_gate_on_repository_gives_its_verdict() {
    let state = many_repositories().await;
    passing_run(&state, "run-one", "9001", SYSTEM_ID);
    assert_eq!(verdict(&state).await, "run-one");
}

#[tokio::test(flavor = "multi_thread")]
async fn one_run_in_a_gate_off_repository_answers_enforcement_off() {
    let state = many_repositories().await;
    passing_run(&state, "run-off", "9005", SYSTEM_ID);
    assert_eq!(verdict(&state).await, "off");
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
    let answer = verdict(&state).await;
    assert!(
        answer.contains("recorded not-applicable decision"),
        "{answer}"
    );
    assert!(answer.contains("9003"), "{answer}");
    assert!(answer.contains("repository_id is required"), "{answer}");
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
    passing_run(&state, "run-own", "9002", SYSTEM_ID);
    passing_run(&state, "run-gone", "9001", SYSTEM_ID);
    soft_delete(&state, "run-gone");
    passing_run(&state, "run-foreign", "9003", "system-other");
    assert_eq!(verdict(&state).await, "run-own");
}
