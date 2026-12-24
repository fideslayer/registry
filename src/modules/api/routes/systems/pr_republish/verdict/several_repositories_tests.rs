//! Verdicts, webhook checks and republished checks of a System that links two GitHub repositories.
use super::super::super::pr_validations_seed::{seed_flow, seed_run, RunSeed};
use super::super::github_mock::{github_app, github_app_seen};
use crate::modules::api::service::{
    github_app_webhook_delivery::PullTarget,
    github_app_webhook_target::check_body_for,
    systems_service::{
        pr_republish::pulls::republish,
        pr_validations::{
            missing_runs::linked_verdict,
            service::{commit_verdict, lookup_commit, Lookup},
            PrValidationQuery,
        },
    },
    ApiError, AppState,
};
use crate::modules::api::service_tests::pr_validations_test_support::{
    fixture, get, link, SHA, SYSTEM_ID,
};
use axum::http::{header::AUTHORIZATION, HeaderMap, StatusCode};
use std::sync::Arc;

/// Links repositories 123 and 456 and seeds a passing Run of pull request 7 in repository 456.
async fn passing_run_in_the_second_repository() -> (Arc<AppState>, String) {
    let (state, base) = fixture().await;
    link(&base, SYSTEM_ID, "123", "owner/api").await;
    // The link endpoint keeps one link per System, so the second row is written directly.
    let second = "INSERT INTO system_github_repositories SELECT system_id, '456', 'owner/web', created_at FROM system_github_repositories";
    state
        .with_db(|db| Ok(db.execute(second, &[])?))
        .expect("second link");
    seed_flow(&state, "flow-web", SYSTEM_ID);
    seed_passing_run(&state, "run-web", "456");
    (state, base)
}

/// Seeds a passing Run of pull request 7 for the commit in one repository.
fn seed_passing_run(state: &AppState, id: &str, repository_id: &str) {
    let run = RunSeed {
        id,
        flow_id: "flow-web",
        repository_id,
        created_at: "2026-11-01T00:00:00Z",
        status: "done",
        review: Some("pass"),
    };
    seed_run(state, &run);
}

/// Reads the verdict of the commit as a user: the Run id, `no_run`, or the refusal text.
/// The fake GitHub reports open pull request 7 with this head in every repository.
async fn read(state: &AppState, repository_id: Option<&str>, github: bool) -> String {
    let mut headers = HeaderMap::new();
    headers.insert(AUTHORIZATION, "Bearer allowed".parse().unwrap());
    let query = PrValidationQuery {
        sha: Some(SHA.to_string()),
        repository_id: repository_id.map(str::to_string),
    };
    let app = github_app(Some(SHA)).await;
    match lookup_commit(state, &headers, SYSTEM_ID, &query, github.then_some(app)).await {
        Ok(Lookup::Found(validation)) => validation.run_id,
        Ok(Lookup::NoRun) => "no_run".to_string(),
        Ok(Lookup::NotLinked { repository }) => format!("not_linked {repository:?}"),
        Ok(_) => "other".to_string(),
        Err(ApiError::BadRequest(message)) => message,
        Err(error) => error.to_string(),
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn a_commit_on_record_in_both_repositories_needs_the_repository_id() {
    let (state, base) = passing_run_in_the_second_repository().await;
    seed_passing_run(&state, "run-api", "123");
    assert!(read(&state, None, false)
        .await
        .contains("repository_id is required"));
    assert_eq!(read(&state, Some("123"), false).await, "run-api");
    assert_eq!(read(&state, Some("456"), false).await, "run-web");
    assert_eq!(
        read(&state, Some("999"), false).await,
        "not_linked Some(\"999\")"
    );
    let url = format!("{base}/systems/{SYSTEM_ID}/pr-validations/missing-runs?sha={SHA}");
    for (id, code) in [
        ("", 400),
        ("&repository_id=123", 200),
        ("&repository_id=456", 200),
    ] {
        let request = reqwest::Client::new().post(format!("{url}{id}"));
        let response = request.bearer_auth("allowed").send().await.unwrap();
        assert_eq!(response.status().as_u16(), code, "{id}");
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn a_commit_of_an_open_pull_request_without_a_run_does_not_get_the_other_verdict() {
    let (state, _base) = passing_run_in_the_second_repository().await;
    assert!(read(&state, None, true)
        .await
        .contains("repository_id is required"));
    assert_eq!(read(&state, Some("123"), true).await, "no_run");
    assert_eq!(read(&state, Some("456"), true).await, "run-web");
}

#[tokio::test(flavor = "multi_thread")]
async fn a_user_reads_the_verdict_of_a_commit_in_the_second_repository() {
    let (_state, base) = passing_run_in_the_second_repository().await;
    let (status, body) = get(&base, SYSTEM_ID, "allowed", &format!("?sha={SHA}")).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["run_id"], "run-web");
}

#[tokio::test(flavor = "multi_thread")]
async fn an_open_pull_request_without_a_run_makes_the_commit_ambiguous_for_missing_runs() {
    // Repository 456 has a passing Run. Repository 123 has no Run, but GitHub has open pull request 7.
    let (state, _base) = passing_run_in_the_second_repository().await;
    let app = github_app(Some(SHA)).await;
    let refusal = linked_verdict(&state, Some(app), SYSTEM_ID, SHA, None)
        .await
        .expect_err("two repositories have the commit");
    assert!(matches!(
        &refusal,
        ApiError::BadRequest(message) if message.contains("owner/api") && message.contains("owner/web")
    ));
    // Without GitHub, only the Run records the commit, so its repository is the one.
    let (_, validation) = linked_verdict(&state, None, SYSTEM_ID, SHA, None)
        .await
        .expect("one recorded repository")
        .expect("the Run");
    assert_eq!(validation.run_id, "run-web");
}

#[tokio::test(flavor = "multi_thread")]
async fn the_same_pull_request_number_in_the_other_repository_has_no_verdict() {
    let (state, _base) = passing_run_in_the_second_repository().await;
    let verdict = |name: &str, id: &str| {
        commit_verdict(&state, SYSTEM_ID, name, id, SHA, Some(7), Some(SHA)).expect("verdict")
    };
    assert!(matches!(verdict("owner/web", "456"), Lookup::Found(_)));
    assert!(matches!(verdict("owner/api", "123"), Lookup::NoRun));
}

#[tokio::test(flavor = "multi_thread")]
async fn a_webhook_for_the_second_repository_finds_the_system() {
    let (state, _base) = passing_run_in_the_second_repository().await;
    let target = PullTarget {
        repository_id: "456".to_string(),
        repository: "owner/web".to_string(),
        pr_number: 7,
        head_sha: SHA.to_string(),
    };
    let check = check_body_for(&state, &target)
        .expect("lookup")
        .expect("check");
    assert_eq!((check.0.as_str(), check.1), ("owner/web", 456));
    assert_eq!(check.2["conclusion"], "success");
}

#[tokio::test(flavor = "multi_thread")]
async fn a_republish_failure_in_one_repository_does_not_stop_the_other() {
    let (state, _base) = passing_run_in_the_second_repository().await;
    let whole = republish(&state, SYSTEM_ID, github_app(Some(SHA)).await).await;
    assert_eq!(whole, Ok(()));
    // The API refuses such an id, so the row is written directly. It fails before any GitHub call.
    let break_first = "UPDATE system_github_repositories SET github_repository_id = 'odd' WHERE github_repository_id = '123'";
    state
        .with_db(|db| Ok(db.execute(break_first, &[])?))
        .expect("row");
    let (app, seen) = github_app_seen(Some(SHA)).await;
    let error = republish(&state, SYSTEM_ID, app)
        .await
        .expect_err("one repository fails");
    assert!(error.starts_with("owner/api: "), "{error}");
    assert!(!error.contains("owner/web"), "{error}");
    assert!(!seen.lock().unwrap().is_empty());
}
