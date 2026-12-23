//! Shared setup for the verdicts of a System that links 21 GitHub repositories above the search limit.
use super::super::super::pr_validations_seed::{seed_flow, seed_run, RunSeed};
use super::super::github_mock::github_app_seen;
use crate::modules::api::service::{
    systems_service::pr_validations::{
        service::{lookup_commit, Lookup},
        PrValidationQuery,
    },
    AppState,
};
use crate::modules::api::service_tests::pr_validations_test_support::{fixture, SHA, SYSTEM_ID};
use axum::http::{header::AUTHORIZATION, HeaderMap};
use std::sync::Arc;

/// Runs one statement on the database.
fn sql(state: &AppState, statement: &str) {
    state
        .with_db(|db| Ok(db.batch_execute(statement)?))
        .expect("statement");
}

/// Links 21 repositories 9001 to 9021. The gate stays on in 9001 to 9004 and is off in the others.
pub(super) async fn many_repositories() -> Arc<AppState> {
    let (state, _base) = fixture().await;
    sql(&state, &format!("INSERT INTO system_github_repositories (system_id, github_repository_id, repository, created_at) SELECT '{SYSTEM_ID}', (9000 + n)::text, 'owner/repository-' || n, 'now' FROM generate_series(1, 21) AS n; UPDATE system_github_repositories SET pr_gate_enforcement = FALSE WHERE github_repository_id::bigint > 9004"));
    state
}

/// Seeds the Flow of one System and a passing Run of pull request 7 in one repository.
pub(super) fn passing_run(state: &AppState, id: &str, repository_id: &str, system_id: &str) {
    let flow = format!("flow-{id}");
    seed_flow(state, &flow, system_id);
    let run = RunSeed {
        id,
        flow_id: &flow,
        repository_id,
        created_at: "2026-11-01T00:00:00Z",
        status: "done",
        review: Some("pass"),
    };
    seed_run(state, &run);
}

/// Soft-deletes one Run, as the registry does when a Run is removed.
pub(super) fn soft_delete(state: &AppState, id: &str) {
    let at = "2026-11-03T00:00:00Z";
    sql(
        state,
        &format!("UPDATE runs SET deleted_at = '{at}' WHERE id = '{id}'"),
    );
}

/// Turns the workspace switch on, so "not applicable" records count.
pub(super) fn switch_on(state: &AppState) {
    sql(state, "INSERT INTO workspace_validation_settings (workspace_id, allow_not_applicable_validation, updated_by, updated_at) VALUES ('workspace-main', TRUE, 'auth0|owner', 'now') ON CONFLICT (workspace_id) DO UPDATE SET allow_not_applicable_validation = TRUE");
}

/// Records a "not applicable" decision for the commit in one repository.
pub(super) fn record(state: &AppState, repository_id: &str) {
    sql(state, &format!("INSERT INTO pr_not_applicable_records (repository_id, pr_number, head_sha, system_id, reason, recorded_by, recorded_at) VALUES ('{repository_id}', 7, '{SHA}', '{SYSTEM_ID}', 'docs only', 'auth0|editor', '2026-11-02T00:00:00Z')"));
}

/// Reads the verdict of the commit as a user, with a fake GitHub that has an open pull request
/// with this commit as head. Asserts that GitHub was never asked. Gives the answer as text.
pub(super) async fn verdict(state: &AppState) -> String {
    let mut headers = HeaderMap::new();
    headers.insert(AUTHORIZATION, "Bearer allowed".parse().unwrap());
    let query = PrValidationQuery {
        sha: Some(SHA.to_string()),
        repository_id: None,
    };
    let (app, seen) = github_app_seen(Some(SHA)).await;
    let found = lookup_commit(state, &headers, SYSTEM_ID, &query, Some(app)).await;
    assert_eq!(seen.lock().unwrap().len(), 0);
    match found {
        Ok(Lookup::Found(validation)) => validation.run_id,
        Ok(Lookup::EnforcementOff(repository)) => {
            format!("off {}", repository.unwrap_or_default())
        }
        Ok(Lookup::NoRun) => "no_run".to_string(),
        Ok(Lookup::NotApplicable(reason)) => reason,
        Ok(_) => "other".to_string(),
        Err(error) => error.to_string(),
    }
}
