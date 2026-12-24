//! Verdicts above the search limit that no record decides.
use super::above_limit_carried_support::{keep_approvals, read_counted, sql, EARLIER};
use super::above_limit_support::{many_repositories, passing_run, record, switch_on};
use crate::modules::api::service_tests::pr_validations_test_support::SYSTEM_ID;

#[tokio::test(flavor = "multi_thread")]
async fn a_later_commit_gets_the_carried_approval_and_a_gate_off_repository_is_not_asked() {
    let state = many_repositories().await;
    keep_approvals(&state, "'9001', '9005'");
    passing_run(&state, "run-earlier", "9001", SYSTEM_ID);
    sql(
        &state,
        &format!("UPDATE runs SET github_head_sha = '{EARLIER}' WHERE id = 'run-earlier'"),
    );
    assert_eq!(read_counted(&state).await, ("run-earlier".to_string(), 3));
}

#[tokio::test(flavor = "multi_thread")]
async fn a_stored_run_that_does_not_decode_is_a_server_error() {
    let state = many_repositories().await;
    keep_approvals(&state, "'9001', '9005'");
    passing_run(&state, "run-earlier", "9001", SYSTEM_ID);
    sql(
        &state,
        &format!("UPDATE runs SET github_head_sha = '{EARLIER}' WHERE id = 'run-earlier'"),
    );
    sql(
        &state,
        "UPDATE runs SET data = 'not json' WHERE id = 'run-earlier'",
    );
    let (answer, _) = read_counted(&state).await;
    assert!(
        answer.starts_with("stored data could not be decoded"),
        "{answer}"
    );
}

/// Repositories 9002 to 9004 have the same head and are not asked: the known shared-commit limit.
#[tokio::test(flavor = "multi_thread")]
async fn a_commit_without_a_run_in_such_a_repository_has_no_run() {
    let state = many_repositories().await;
    keep_approvals(&state, "'9001'");
    assert_eq!(read_counted(&state).await, ("no_run".to_string(), 3));
}

#[tokio::test(flavor = "multi_thread")]
async fn a_later_commit_gets_the_carried_not_applicable_reason() {
    let state = many_repositories().await;
    keep_approvals(&state, "'9001'");
    switch_on(&state);
    record(&state, "9001");
    sql(
        &state,
        &format!("UPDATE pr_not_applicable_records SET head_sha = '{EARLIER}'"),
    );
    assert_eq!(read_counted(&state).await.0, "docs only");
}

#[tokio::test(flavor = "multi_thread")]
async fn two_repositories_with_the_pull_request_are_ambiguous() {
    let state = many_repositories().await;
    keep_approvals(&state, "'9001', '9002'");
    let (answer, _) = read_counted(&state).await;
    assert!(
        answer.contains("more than one linked repository"),
        "{answer}"
    );
}
