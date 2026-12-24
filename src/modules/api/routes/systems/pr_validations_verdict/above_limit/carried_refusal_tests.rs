//! Refusals above the search limit that stay when no record decides.
use super::super::github_mock::github_app_failing;
use super::above_limit_carried_support::{
    keep_approvals, read, read_counted, read_repository, silent_github, sql,
};
use super::above_limit_support::{many_repositories, record, switch_on};
use axum::http::StatusCode;

#[tokio::test(flavor = "multi_thread")]
async fn gate_off_and_head_commit_repositories_are_not_asked() {
    let state = many_repositories().await;
    keep_approvals(&state, "'9005'");
    let (answer, requests) = read_counted(&state).await;
    assert!(answer.contains("too many GitHub repositories"), "{answer}");
    assert_eq!(requests, 0);
}

#[tokio::test(flavor = "multi_thread")]
async fn more_than_five_such_repositories_are_not_asked() {
    let state = many_repositories().await;
    sql(&state, "UPDATE system_github_repositories SET pr_gate_enforcement = TRUE WHERE github_repository_id IN ('9005', '9006')");
    keep_approvals(&state, "'9001', '9002', '9003', '9004', '9005', '9006'");
    let (answer, requests) = read_counted(&state).await;
    assert!(answer.contains("too many GitHub repositories"), "{answer}");
    assert_eq!(requests, 0);
}

#[tokio::test(flavor = "multi_thread")]
async fn a_record_of_the_commit_stops_the_search() {
    let state = many_repositories().await;
    keep_approvals(&state, "'9001'");
    switch_on(&state);
    record(&state, "9003");
    let (answer, requests) = read_counted(&state).await;
    assert!(answer.contains("too many GitHub repositories"), "{answer}");
    assert_eq!(requests, 0);
}

#[tokio::test(flavor = "multi_thread")]
async fn a_github_failure_is_not_the_refusal() {
    let state = many_repositories().await;
    keep_approvals(&state, "'9001'");
    let app = github_app_failing(StatusCode::OK, StatusCode::INTERNAL_SERVER_ERROR).await;
    let answer = read(&state, app).await;
    assert!(!answer.contains("too many GitHub repositories"), "{answer}");
    assert!(answer.contains("github unavailable"), "{answer}");
}

#[tokio::test(flavor = "multi_thread")]
async fn a_silent_github_ends_the_lookup_of_one_repository() {
    let state = many_repositories().await;
    let answer = read_repository(&state, silent_github().await, Some("9001")).await;
    assert!(answer.contains("github unavailable"), "{answer}");
}

#[tokio::test(flavor = "multi_thread")]
async fn a_silent_github_above_the_limit_is_not_the_refusal_and_not_no_run() {
    let state = many_repositories().await;
    keep_approvals(&state, "'9001'");
    let answer = read(&state, silent_github().await).await;
    assert!(answer.contains("github unavailable"), "{answer}");
}
