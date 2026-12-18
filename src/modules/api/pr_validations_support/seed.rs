use super::*;
use serde_json::json;

/// Inserts a Flow that belongs to one System.
pub(super) fn seed_flow(state: &AppState, flow_id: &str, system_id: &str) {
    let data = json!({"id": flow_id, "system_id": system_id, "name": flow_id, "created_at": "2026-11-01T00:00:00Z"}).to_string();
    state
        .with_db(|db| {
            db.execute(
                "INSERT INTO flows (id, data, created_at) VALUES ($1, $2, $3)",
                &[&flow_id, &data, &"2026-11-01T00:00:00Z"],
            )?;
            Ok(())
        })
        .expect("flow");
}

/// One Run to insert with GitHub pull request context for a commit.
pub(super) struct RunSeed<'text> {
    pub(super) id: &'text str,
    pub(super) flow_id: &'text str,
    pub(super) repository_id: &'text str,
    pub(super) created_at: &'text str,
    pub(super) status: &'text str,
    pub(super) review: Option<&'text str>,
}

/// Inserts a Run with the GitHub lookup columns set to the commit under test.
pub(super) fn seed_run(state: &AppState, run: &RunSeed<'_>) {
    let data = json!({"id": run.id, "flow_id": run.flow_id, "status": run.status, "review_decision": run.review, "created_at": run.created_at}).to_string();
    state
        .with_db(|db| {
            db.execute(
                "INSERT INTO runs (id, flow_id, data, created_at, github_repository_id, github_repository, github_pr_number, github_head_sha) VALUES ($1, $2, $3, $4, $5, 'owner/name', 7, $6)",
                &[&run.id, &run.flow_id, &data, &run.created_at, &run.repository_id, &super::pr_validations_test_support::SHA],
            )?;
            Ok(())
        })
        .expect("run");
}
