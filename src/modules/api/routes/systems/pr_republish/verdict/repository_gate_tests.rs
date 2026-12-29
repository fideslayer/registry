//! Gate values of each linked repository in one System that links two GitHub repositories.
use super::super::super::pr_validations_seed::{seed_flow, seed_run, RunSeed};
use super::super::github_mock::github_app;
use crate::modules::api::service::{
    github_app_webhook_delivery::PullTarget,
    github_app_webhook_target::check_body_for,
    systems_service::pr_validations::{
        service::{commit_verdict, lookup_commit, Lookup},
        PrValidationQuery,
    },
    ApiError, AppState,
};
use crate::modules::api::service_tests::pr_validations_test_support::{fixture, SHA, SYSTEM_ID};
use axum::http::{header::AUTHORIZATION, HeaderMap};
use std::sync::Arc;

/// A commit that comes after the approved commit in the same pull request.
const NEW_SHA: &str = "fedcba9876543210fedcba9876543210fedcba98";

/// Runs one statement on the database.
fn sql(state: &AppState, statement: &str) {
    state
        .with_db(|db| Ok(db.batch_execute(statement)?))
        .expect("statement");
}

/// Links repositories 123 and 456 with no gate value of their own, and gives the API base too.
async fn two_repositories_with_api() -> (Arc<AppState>, String) {
    let (state, base) = fixture().await;
    for (id, name) in [("123", "owner/api"), ("456", "owner/web")] {
        let link = format!("INSERT INTO system_github_repositories (system_id, github_repository_id, repository, created_at) VALUES ('{SYSTEM_ID}', '{id}', '{name}', 'now')");
        sql(&state, &link);
    }
    seed_flow(&state, "flow-both", SYSTEM_ID);
    (state, base)
}

/// Links repositories 123 and 456 with no gate value of their own.
async fn two_repositories() -> Arc<AppState> {
    two_repositories_with_api().await.0
}

/// Seeds an approved Run of pull request 7 for the old commit in one repository.
fn approve(state: &AppState, id: &str, repository_id: &str) {
    let run = RunSeed {
        id,
        flow_id: "flow-both",
        repository_id,
        created_at: "2026-11-01T00:00:00Z",
        status: "done",
        review: Some("pass"),
    };
    seed_run(state, &run);
}

/// Names the verdict of pull request 7 for one commit of one repository.
fn verdict(state: &AppState, repository_id: &str, sha: &str) -> String {
    let found = commit_verdict(
        state,
        SYSTEM_ID,
        "owner/any",
        repository_id,
        sha,
        Some(7),
        Some(sha),
    );
    named(found)
}

/// Gives a short name for a lookup result.
fn named(found: Result<Lookup, ApiError>) -> String {
    match found {
        Ok(Lookup::Found(validation)) => validation.run_id,
        Ok(Lookup::EnforcementOff) => "off".to_string(),
        Ok(Lookup::NotApplicable(reason)) => reason,
        Ok(Lookup::NoRun) => "no_run".to_string(),
        Ok(Lookup::NotLinked { repository }) => format!("not_linked {repository:?}"),
        Err(error) => error.to_string(),
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn a_new_commit_needs_a_new_approval_only_in_the_head_commit_repository() {
    let state = two_repositories().await;
    approve(&state, "run-api", "123");
    approve(&state, "run-web", "456");
    sql(&state, "UPDATE systems SET dismiss_stale_approvals = FALSE");
    assert_eq!(verdict(&state, "123", NEW_SHA), "run-api");
    sql(&state, "UPDATE system_github_repositories SET dismiss_stale_approvals = TRUE WHERE github_repository_id = '123'");
    assert_eq!(verdict(&state, "123", NEW_SHA), "no_run");
    assert_eq!(verdict(&state, "456", NEW_SHA), "run-web");
    assert_eq!(verdict(&state, "123", SHA), "run-api");
    // The value of the link also counts when the System is the strict one.
    sql(&state, "UPDATE systems SET dismiss_stale_approvals = TRUE; UPDATE system_github_repositories SET dismiss_stale_approvals = FALSE WHERE github_repository_id = '456'");
    assert_eq!(verdict(&state, "123", NEW_SHA), "no_run");
    assert_eq!(verdict(&state, "456", NEW_SHA), "run-web");
}

#[tokio::test(flavor = "multi_thread")]
async fn an_earlier_not_applicable_record_follows_the_scope_of_the_repository() {
    let state = two_repositories().await;
    sql(&state, "INSERT INTO workspace_validation_settings (workspace_id, allow_not_applicable_validation, updated_by, updated_at) VALUES ('workspace-main', TRUE, 'auth0|owner', 'now') ON CONFLICT (workspace_id) DO UPDATE SET allow_not_applicable_validation = TRUE");
    for id in ["123", "456"] {
        let record = format!("INSERT INTO pr_not_applicable_records (repository_id, pr_number, head_sha, system_id, reason, recorded_by, recorded_at) VALUES ('{id}', 7, '{SHA}', '{SYSTEM_ID}', 'docs only', 'auth0|editor', '2026-11-02T00:00:00Z')");
        sql(&state, &record);
    }
    sql(&state, "UPDATE systems SET dismiss_stale_approvals = FALSE; UPDATE system_github_repositories SET dismiss_stale_approvals = TRUE WHERE github_repository_id = '123'");
    assert_eq!(verdict(&state, "123", NEW_SHA), "no_run");
    assert_eq!(verdict(&state, "456", NEW_SHA), "docs only");
}

#[tokio::test(flavor = "multi_thread")]
async fn enforcement_can_be_off_in_one_repository_only() {
    let state = two_repositories().await;
    sql(&state, "UPDATE system_github_repositories SET pr_gate_enforcement = FALSE WHERE github_repository_id = '456'");
    assert_eq!(verdict(&state, "123", SHA), "no_run");
    assert_eq!(verdict(&state, "456", SHA), "off");
    for (id, name, conclusion) in [
        ("123", "owner/api", "failure"),
        ("456", "owner/web", "success"),
    ] {
        let target = PullTarget {
            repository_id: id.to_string(),
            repository: name.to_string(),
            pr_number: 7,
            head_sha: SHA.to_string(),
        };
        let check = check_body_for(&state, &target)
            .expect("lookup")
            .expect("check");
        assert_eq!(check.2["conclusion"], conclusion, "{}", check.2);
    }
    sql(&state, "UPDATE systems SET pr_gate_enforcement = FALSE; UPDATE system_github_repositories SET pr_gate_enforcement = TRUE WHERE github_repository_id = '123'");
    assert_eq!(verdict(&state, "123", SHA), "no_run");
    assert_eq!(verdict(&state, "456", SHA), "off");
}

/// Reads the verdict of the commit as a user. The fake GitHub reports an open pull request with
/// this head in every repository.
async fn user_verdict(state: &AppState, repository_id: Option<&str>, github: bool) -> String {
    let mut headers = HeaderMap::new();
    headers.insert(AUTHORIZATION, "Bearer allowed".parse().unwrap());
    let query = PrValidationQuery {
        sha: Some(SHA.to_string()),
        repository_id: repository_id.map(str::to_string),
    };
    let app = github_app(Some(SHA)).await;
    named(lookup_commit(state, &headers, SYSTEM_ID, &query, github.then_some(app)).await)
}

#[tokio::test(flavor = "multi_thread")]
async fn a_repository_with_enforcement_off_does_not_answer_for_the_other() {
    let state = two_repositories().await;
    sql(&state, "UPDATE system_github_repositories SET pr_gate_enforcement = FALSE WHERE github_repository_id = '456'");
    assert_eq!(user_verdict(&state, None, false).await, "no_run");
    approve(&state, "run-api", "123");
    assert_eq!(user_verdict(&state, None, false).await, "run-api");
    assert!(user_verdict(&state, None, true)
        .await
        .contains("repository_id is required"));
    assert_eq!(user_verdict(&state, Some("123"), true).await, "run-api");
    assert_eq!(user_verdict(&state, Some("456"), true).await, "off");
    sql(&state, "UPDATE systems SET pr_gate_enforcement = FALSE");
    assert_eq!(user_verdict(&state, None, false).await, "off");
}

#[tokio::test(flavor = "multi_thread")]
async fn the_order_of_the_links_does_not_change_the_verdict() {
    // Links are read by repository name, so the first and the second repository are off in turn.
    for (off, on) in [("123", "456"), ("456", "123")] {
        let (state, base) = two_repositories_with_api().await;
        let switch = format!("UPDATE system_github_repositories SET pr_gate_enforcement = FALSE WHERE github_repository_id = '{off}'");
        sql(&state, &switch);
        // No repository is known to have the commit, so the answer does not approve it.
        assert_eq!(user_verdict(&state, None, false).await, "no_run");
        approve(&state, "run-on", on);
        assert_eq!(user_verdict(&state, None, false).await, "run-on");
        let url = format!("{base}/systems/{SYSTEM_ID}/pr-validations/missing-runs?sha={SHA}");
        let request = reqwest::Client::new().post(url).bearer_auth("allowed");
        let response = request.send().await.unwrap();
        assert_eq!(response.status().as_u16(), 200);
        // The commit has a Run for the only planned Flow, so no Run is started.
        let body: serde_json::Value =
            serde_json::from_str(&response.text().await.unwrap()).unwrap();
        assert_eq!(body["started"], serde_json::json!([]));
    }
}
