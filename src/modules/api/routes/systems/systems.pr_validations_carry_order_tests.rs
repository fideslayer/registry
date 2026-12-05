use super::super::pr_validations_seed::seed_flow;
use super::super::pr_validations_test_support::{fixture, link, SYSTEM_ID};
use super::github_mock::github_app;
use crate::modules::api::service::{
    systems_repository::set_dismiss_stale_approvals,
    systems_service::pr_validations::service::{lookup, Lookup},
    AppState,
};
use axum::http::{header::AUTHORIZATION, HeaderMap};
use serde_json::json;
use std::sync::Arc;

#[path = "systems.pr_validations_carry_system_scope_tests.rs"]
mod system_scope_tests;

const OLD_SHA: &str = "0123456789abcdef0123456789abcdef01234567";
const OTHER_SHA: &str = "1111111111111111111111111111111111111111";
const NEW_SHA: &str = "fedcba9876543210fedcba9876543210fedcba98";
const FIRST: &str = "2026-11-01T00:00:00Z";
const SECOND: &str = "2026-11-02T00:00:00Z";
const RERUN: &str = "2026-11-03T00:00:00Z";

/// Inserts a Run of PR 7 for one commit of this System's Flow, with its verdict inputs.
fn seed_run(
    state: &AppState,
    id: &str,
    sha: &str,
    created_at: &str,
    status: &str,
    review: Option<&str>,
) {
    seed_flow_run(state, "flow-checkout", id, sha, created_at, status, review);
}

/// Inserts a Run of PR 7 for one commit of the given Flow, with its verdict inputs.
fn seed_flow_run(
    state: &AppState,
    flow_id: &str,
    id: &str,
    sha: &str,
    created_at: &str,
    status: &str,
    review: Option<&str>,
) {
    let data = json!({"id": id, "flow_id": flow_id, "status": status, "review_decision": review, "created_at": created_at}).to_string();
    state
        .with_db(|db| {
            db.execute(
                "INSERT INTO runs (id, flow_id, data, created_at, github_repository_id, github_repository, github_pr_number, github_head_sha) VALUES ($1, $2, $3, $4, '123', 'owner/name', 7, $5)",
                &[&id, &flow_id, &data, &created_at, &sha],
            )?;
            Ok(())
        })
        .expect("run");
}

/// Starts a linked System that keeps approvals, with no Run yet.
async fn setup() -> (Arc<AppState>, String) {
    let (state, base) = fixture().await;
    link(&base, SYSTEM_ID, "123", "owner/name").await;
    set_dismiss_stale_approvals(&state, SYSTEM_ID, false).expect("setting");
    seed_flow(&state, "flow-checkout", SYSTEM_ID);
    (state, base)
}

/// Looks up the new commit for PR 7, with the GitHub App confirming the new commit as PR head.
async fn verdict(state: &AppState) -> Lookup {
    let mut headers = HeaderMap::new();
    headers.insert(AUTHORIZATION, "Bearer gha-main".parse().unwrap());
    let app = github_app(Some(NEW_SHA)).await;
    lookup(state, &headers, SYSTEM_ID, Some(NEW_SHA), Some(app))
        .await
        .expect("lookup")
}

#[tokio::test(flavor = "multi_thread")]
async fn newer_failed_commit_blocks_carry_over_after_earlier_commit_is_rerun() {
    let (state, _base) = setup().await;
    seed_run(&state, "run-a1", OLD_SHA, FIRST, "done", Some("pass"));
    seed_run(&state, "run-b", OTHER_SHA, SECOND, "failed", None);
    seed_run(&state, "run-a2", OLD_SHA, RERUN, "done", Some("pass"));
    assert!(matches!(verdict(&state).await, Lookup::NoRun));
}

#[tokio::test(flavor = "multi_thread")]
async fn newest_approved_commit_carries_over_when_earlier_commit_is_approved() {
    let (state, _base) = setup().await;
    seed_run(&state, "run-a", OLD_SHA, FIRST, "done", Some("pass"));
    seed_run(&state, "run-b", OTHER_SHA, SECOND, "done", Some("pass"));
    let found = verdict(&state).await;
    assert!(matches!(&found, Lookup::Found(validation) if validation.run_id == "run-b"));
}
