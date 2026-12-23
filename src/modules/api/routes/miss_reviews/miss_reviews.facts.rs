use crate::modules::api::service::{
    ApiError, AppState, ChangeKind, Flow, ReviewDecision, RunPlan, RunStatus, StoredRun,
};

/// One earlier Go Run of a System with the data the classifier needs.
pub(super) struct GoRun {
    /// The stored Run.
    pub(super) stored: StoredRun,
    /// Pull request number recorded on the Run.
    pub(super) pr_number: Option<i64>,
    /// Head commit recorded on the Run.
    pub(super) head_sha: Option<String>,
    /// Repository id and name recorded on the Run.
    pub(super) repository: Option<(String, String)>,
    /// Plan saved for the Run.
    pub(super) plan: Option<RunPlan>,
}

/// Loads the System's Runs that passed review, newest first, and the System's Flows.
pub(super) fn load(state: &AppState, system_id: &str) -> Result<(Vec<GoRun>, Vec<Flow>), ApiError> {
    state.with_db(|db| {
        let rows = db.query(
            "SELECT r.data, r.github_pr_number, r.github_head_sha, \
             r.github_repository_id, r.github_repository \
             FROM runs r JOIN flows f ON f.id = r.flow_id \
             WHERE r.deleted_at IS NULL AND f.data::jsonb ->> 'system_id' = $1 \
             ORDER BY r.created_at DESC, r.id DESC",
            &[&system_id],
        ).map_err(ApiError::read)?;
        let plans_exist = db.query_one("SELECT to_regclass('run_plans') IS NOT NULL", &[]).map_err(ApiError::read)?;
        let mut runs = Vec::new();
        for row in rows {
            let stored: StoredRun = serde_json::from_str(&row.get::<_, String>(0))?;
            let run = &stored.run;
            let passed = matches!(
                run.review_decision,
                Some(ReviewDecision::Pass | ReviewDecision::Exception)
            );
            if run.status != RunStatus::Done || !passed {
                continue;
            }
            let plan = if plans_exist.get::<_, bool>(0) {
                plan_of(db, &run.id)?
            } else {
                None
            };
            let repository = row.get::<_, Option<String>>(3).zip(row.get(4));
            runs.push(GoRun {
                repository,
                pr_number: row.get(1),
                head_sha: row.get(2),
                plan,
                stored,
            });
        }
        let flows = crate::modules::api::service::load_flows(db)?
            .into_iter()
            .filter(|flow| flow.system_id.as_deref() == Some(system_id))
            .collect();
        Ok((runs, flows))
    })
}

/// Reads the plan the plan PR stores in `run_plans`.
fn plan_of(db: &mut postgres::Client, run_id: &str) -> Result<Option<RunPlan>, ApiError> {
    let rows = db.query("SELECT plan FROM run_plans WHERE run_id = $1", &[&run_id]).map_err(ApiError::read)?;
    rows.first()
        .map(|row| Ok(serde_json::from_str(&row.get::<_, String>(0))?))
        .transpose()
}

/// Reports whether a Flow carries the area kind as a tag.
pub(super) fn tagged(flow: &Flow, kind: ChangeKind) -> bool {
    let want = serde_json::to_value(kind).ok();
    serde_json::to_value(&flow.tags)
        .ok()
        .and_then(|tags| tags.as_array().cloned())
        .is_some_and(|tags| tags.iter().any(|tag| Some(tag) == want.as_ref()))
}
