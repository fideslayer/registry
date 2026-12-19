//! The user session caller and the GitHub Actions caller read the same verdict for one commit.
use super::super::pr_validations_seed::seed_flow;
use super::super::pr_validations_test_support::{fixture, link, SYSTEM_ID};
use super::github_mock::github_app;
use crate::modules::api::service::{
    github_app_auth::GithubAppConfig,
    systems_repository::set_dismiss_stale_approvals,
    systems_service::pr_validations::service::{lookup, Lookup},
    AppState,
};
use axum::http::{header::AUTHORIZATION, HeaderMap};
use serde_json::{json, Value};
use std::sync::Arc;

const OLD_SHA: &str = "0123456789abcdef0123456789abcdef01234567";
const NEW_SHA: &str = "fedcba9876543210fedcba9876543210fedcba98";

/// Starts a System with the given approval scope and seeds an approved Run of PR 7 on the old commit.
async fn setup(dismiss_stale_approvals: bool) -> Arc<AppState> {
    let (state, base) = fixture().await;
    link(&base, SYSTEM_ID, "123", "owner/name").await;
    set_dismiss_stale_approvals(&state, SYSTEM_ID, dismiss_stale_approvals).expect("setting");
    seed_flow(&state, "flow-checkout", SYSTEM_ID);
    state
        .with_db(|db| {
            let data = r#"{"id": "run-old", "flow_id": "flow-checkout", "status": "done", "review_decision": "pass", "created_at": "2026-11-01T00:00:00Z"}"#;
            db.execute(
                "INSERT INTO runs (id, flow_id, data, created_at, github_repository_id, github_repository, github_pr_number, github_head_sha) VALUES ('run-old', 'flow-checkout', $1, '2026-11-01T00:00:00Z', '123', 'owner/name', 7, $2)",
                &[&data, &OLD_SHA],
            )?;
            Ok(())
        })
        .expect("run");
    state
}

/// Reads the verdict of the new commit with a bearer token: `gha-main` is the PR 7 workflow, `allowed` a user.
async fn read(state: &AppState, token: &str, app: Option<&GithubAppConfig>) -> Value {
    let mut headers = HeaderMap::new();
    headers.insert(AUTHORIZATION, format!("Bearer {token}").parse().unwrap());
    match lookup(state, &headers, SYSTEM_ID, Some(NEW_SHA), app)
        .await
        .expect("lookup")
    {
        Lookup::Found(validation) => {
            json!({"status": validation.status, "run_id": validation.run_id})
        }
        Lookup::NoRun => json!({"reason": "no_run"}),
        Lookup::NotApplicable(reason) => json!({"not_applicable": reason}),
        _ => json!({"reason": "other"}),
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn user_and_actions_callers_read_the_same_carried_over_approval() {
    let state = setup(false).await;
    let app = github_app(Some(NEW_SHA)).await;
    let actions = read(&state, "gha-main", Some(app)).await;
    let user = read(&state, "allowed", Some(app)).await;
    assert_eq!(actions, json!({"status": "approved", "run_id": "run-old"}));
    assert_eq!(user, actions);
}

#[tokio::test(flavor = "multi_thread")]
async fn user_caller_gets_no_carry_over_when_the_pull_head_is_another_commit() {
    let state = setup(false).await;
    let app = github_app(Some(OLD_SHA)).await;
    let actions = read(&state, "gha-main", Some(app)).await;
    let user = read(&state, "allowed", Some(app)).await;
    assert_eq!(actions, json!({"reason": "no_run"}));
    assert_eq!(user, actions);
}

#[tokio::test(flavor = "multi_thread")]
async fn user_caller_gets_no_carry_over_without_the_github_app() {
    let state = setup(false).await;
    let actions = read(&state, "gha-main", None).await;
    let user = read(&state, "allowed", None).await;
    assert_eq!(user, actions);
    assert_eq!(user, json!({"reason": "no_run"}));
}

#[tokio::test(flavor = "multi_thread")]
async fn both_callers_dismiss_the_stale_approval_when_the_system_says_so() {
    let state = setup(true).await;
    let app = github_app(Some(NEW_SHA)).await;
    let actions = read(&state, "gha-main", Some(app)).await;
    let user = read(&state, "allowed", Some(app)).await;
    assert_eq!(actions, json!({"reason": "no_run"}));
    assert_eq!(user, actions);
}

#[tokio::test(flavor = "multi_thread")]
async fn both_callers_prefer_a_decision_on_this_commit_over_the_carried_over_approval() {
    let state = setup(false).await;
    state
        .with_db(|db| {
            db.execute(
                "INSERT INTO workspace_validation_settings (workspace_id, allow_not_applicable_validation, updated_by, updated_at) VALUES ('workspace-main', true, 'auth0|owner', '2026-11-02T00:00:00Z')",
                &[],
            )?;
            db.execute(
                "INSERT INTO pr_not_applicable_records (repository_id, pr_number, head_sha, system_id, reason, recorded_by, recorded_at) VALUES ('123', 7, $1, $2, 'docs only', 'auth0|editor', '2026-11-02T00:00:00Z')",
                &[&NEW_SHA, &SYSTEM_ID],
            )?;
            Ok(())
        })
        .expect("record");
    let app = github_app(Some(NEW_SHA)).await;
    let actions = read(&state, "gha-main", Some(app)).await;
    let user = read(&state, "allowed", Some(app)).await;
    assert_eq!(actions, json!({"not_applicable": "docs only"}));
    assert_eq!(user, actions);
}
