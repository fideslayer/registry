use super::super::pr_validations_seed::seed_flow;
use super::super::pr_validations_test_support::{fixture, get, link, SYSTEM_ID};
use crate::modules::api::service::{systems_repository::set_dismiss_stale_approvals, AppState};
use reqwest::StatusCode;
use serde_json::{json, Value};

#[path = "systems.pr_validations_keep_approval_rules_tests.rs"]
mod rules_tests;

const OLD_SHA: &str = "0123456789abcdef0123456789abcdef01234567";
const NEW_SHA: &str = "fedcba9876543210fedcba9876543210fedcba98";
const OLD: &str = "2026-11-01T00:00:00Z";
const NEWER: &str = "2026-11-02T00:00:00Z";

/// One Run of the linked repository, with the pull request and commit it recorded.
struct PrRun<'text> {
    id: &'text str,
    status: &'text str,
    review: Option<&'text str>,
    created_at: &'text str,
    pr_number: i64,
    head_sha: &'text str,
}

/// Inserts a Run of the `flow-checkout` Flow with GitHub pull request context.
fn seed_pr_run(state: &AppState, run: &PrRun<'_>) {
    let data = json!({"id": run.id, "flow_id": "flow-checkout", "status": run.status, "review_decision": run.review, "created_at": run.created_at}).to_string();
    state
        .with_db(|db| {
            db.execute(
                "INSERT INTO runs (id, flow_id, data, created_at, github_repository_id, github_repository, github_pr_number, github_head_sha) VALUES ($1, 'flow-checkout', $2, $3, '123', 'owner/name', $4, $5)",
                &[&run.id, &data, &run.created_at, &run.pr_number, &run.head_sha],
            )?;
            Ok(())
        })
        .expect("run");
}

/// Starts the fixture with the System linked to repository 123 and its stale approval setting.
async fn setup(keep_approvals: bool) -> (std::sync::Arc<AppState>, String) {
    let (state, base) = fixture().await;
    link(&base, SYSTEM_ID, "123", "owner/name").await;
    set_dismiss_stale_approvals(&state, SYSTEM_ID, !keep_approvals).expect("setting");
    seed_flow(&state, "flow-checkout", SYSTEM_ID);
    (state, base)
}

/// Calls the gate for the new commit with extra query parameters.
async fn gate(base: &str, extra: &str) -> (StatusCode, Value) {
    get(
        base,
        SYSTEM_ID,
        "gha-main",
        &format!("?sha={NEW_SHA}{extra}"),
    )
    .await
}

/// Seeds an approved Run of PR 7 on the old commit.
fn approved_old_run(state: &AppState) {
    let run = PrRun {
        id: "run-old",
        status: "done",
        review: Some("pass"),
        created_at: OLD,
        pr_number: 7,
        head_sha: OLD_SHA,
    };
    seed_pr_run(state, &run);
}

#[tokio::test(flavor = "multi_thread")]
async fn keeping_system_reuses_approval_of_earlier_commit() {
    let (state, base) = setup(true).await;
    approved_old_run(&state);
    let (status, body) = gate(&base, "&pr=7").await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["status"], "approved");
    assert_eq!(body["run_id"], "run-old");
}

#[tokio::test(flavor = "multi_thread")]
async fn dismissing_system_does_not_reuse_approval() {
    let (state, base) = setup(false).await;
    approved_old_run(&state);
    let (status, body) = gate(&base, "&pr=7").await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert_eq!(body, json!({"reason": "no_run"}));
}
