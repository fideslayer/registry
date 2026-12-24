//! Verdicts and refusals above the search limit that no record decides.
use super::super::github_mock::{github_app_failing, github_app_seen};
use super::above_limit_support::{many_repositories, passing_run, record, switch_on};
use crate::modules::api::service::{
    github_app_auth::GithubAppConfig,
    systems_service::pr_validations::{
        service::{lookup_commit, Lookup},
        PrValidationQuery,
    },
    AppState,
};
use crate::modules::api::service_tests::pr_validations_test_support::{SHA, SYSTEM_ID};
use axum::{
    http::{header::AUTHORIZATION, HeaderMap, StatusCode},
    response::IntoResponse,
};

const EARLIER: &str = "1111111111111111111111111111111111111111";

/// Runs one statement on the database.
fn sql(state: &AppState, statement: &str) {
    state
        .with_db(|db| Ok(db.batch_execute(statement)?))
        .expect("statement");
}

/// Makes these repositories keep the approvals of earlier commits.
fn keep_approvals(state: &AppState, ids: &str) {
    sql(state, &format!("UPDATE system_github_repositories SET dismiss_stale_approvals = FALSE WHERE github_repository_id IN ({ids})"));
}

/// Reads the verdict of the commit as a user: the Run id, `no_run`, the not-applicable reason, or the refusal text.
async fn read(state: &AppState, app: &'static GithubAppConfig) -> String {
    read_repository(state, app, None).await
}

/// The headers and query of a verdict request for the commit, for one repository id or for every linked repository.
fn request(repository_id: Option<&str>) -> (HeaderMap, PrValidationQuery) {
    let mut headers = HeaderMap::new();
    headers.insert(AUTHORIZATION, "Bearer allowed".parse().unwrap());
    let query = PrValidationQuery {
        sha: Some(SHA.to_string()),
        repository_id: repository_id.map(str::to_string),
    };
    (headers, query)
}

/// Reads the verdict of the commit for one repository id, or for every linked repository when `None`.
async fn read_repository(
    state: &AppState,
    app: &'static GithubAppConfig,
    repository_id: Option<&str>,
) -> String {
    let (headers, query) = request(repository_id);
    match lookup_commit(state, &headers, SYSTEM_ID, &query, Some(app)).await {
        Ok(Lookup::Found(validation)) => validation.run_id,
        Ok(Lookup::NoRun) => "no_run".to_string(),
        Ok(Lookup::NotApplicable(reason)) => reason,
        Ok(_) => "other".to_string(),
        Err(error) => error.to_string(),
    }
}

/// Reads with a fake GitHub that has open pull request 7 with this head in every repository.
/// Gives the answer and the number of GitHub requests.
async fn read_counted(state: &AppState) -> (String, usize) {
    let (app, seen) = github_app_seen(Some(SHA)).await;
    let answer = read(state, app).await;
    let requests = seen.lock().unwrap().len();
    (answer, requests)
}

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
async fn a_damaged_stored_run_of_an_earlier_commit_is_a_server_error_without_its_content() {
    let state = many_repositories().await;
    keep_approvals(&state, "'9001', '9005'");
    passing_run(&state, "run-earlier", "9001", SYSTEM_ID);
    sql(
        &state,
        &format!("UPDATE runs SET github_head_sha = '{EARLIER}' WHERE id = 'run-earlier'"),
    );
    sql(
        &state,
        "UPDATE runs SET data = '\"stored-secret\"' WHERE id = 'run-earlier'",
    );
    let (app, _seen) = github_app_seen(Some(SHA)).await;
    let (headers, query) = request(None);
    let error = lookup_commit(&state, &headers, SYSTEM_ID, &query, Some(app))
        .await
        .map(|_answer| ())
        .expect_err("a damaged stored run must not be answered");
    assert!(!error.to_string().contains("stored-secret"));
    let response = error.into_response();
    assert_eq!(response.status(), StatusCode::INTERNAL_SERVER_ERROR);
    let bytes = axum::body::to_bytes(response.into_body(), usize::MAX)
        .await
        .expect("response body");
    assert!(!String::from_utf8_lossy(&bytes).contains("stored-secret"));
}

/// Repositories 9002 to 9004 have the same head and are not asked: the known shared-commit limit.
/// The search finds no verdict, so the answer is the refusal above the limit.
#[tokio::test(flavor = "multi_thread")]
async fn a_commit_without_a_run_in_such_a_repository_keeps_the_refusal() {
    let state = many_repositories().await;
    keep_approvals(&state, "'9001'");
    let (answer, requests) = read_counted(&state).await;
    assert!(answer.contains("too many GitHub repositories"), "{answer}");
    assert_eq!(requests, 3);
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
async fn a_github_failure_is_reported_and_not_read_as_a_refusal() {
    let state = many_repositories().await;
    keep_approvals(&state, "'9001'");
    let app = github_app_failing(StatusCode::OK, StatusCode::INTERNAL_SERVER_ERROR).await;
    let answer = read(&state, app).await;
    assert!(answer.starts_with("github unavailable"), "{answer}");
}
