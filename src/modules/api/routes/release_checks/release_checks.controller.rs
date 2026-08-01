use super::{Json, ReleaseCheck, ReleaseCheckStatus, RunStatus, StoredRun};

/// List release checks operation for the product API server.
pub(crate) async fn list_release_checks(
    super::State(state): super::State<super::Arc<super::AppState>>,
) -> Result<Json<Vec<ReleaseCheck>>, super::ApiError> {
    let db = state.lock_db()?;
    let runs = super::load_runs(&db)?;
    let flows = super::load_flows(&db)?;
    let checks = super::load_release_checks(&db)?
        .into_iter()
        .map(|mut check| {
            check.status = release_check_status(&check, &runs);
            check.synthesis = super::release_check_synthesis(&check, &runs, &flows);
            check
        })
        .collect();
    drop(db);
    Ok(Json(checks))
}

/// Create release check operation for the product API server.
pub(crate) async fn create_release_check(
    super::State(state): super::State<super::Arc<super::AppState>>,
    Json(request): Json<super::CreateReleaseCheckRequest>,
) -> Result<Json<ReleaseCheck>, super::ApiError> {
    let environment_key = request.environment_key.trim().to_string();
    if environment_key.is_empty() {
        return Err(super::ApiError::BadRequest(
            "release check requires a system environment".to_string(),
        ));
    }
    let flow_ids = normalize_ids(request.flow_ids, "release check requires at least one flow")?;
    let run_ids = normalize_optional_ids(request.run_ids);
    let now = super::now_iso();
    let check = ReleaseCheck {
        id: super::Uuid::new_v4().to_string(),
        change_context: request.change_context,
        environment_key,
        flow_ids,
        run_ids,
        status: ReleaseCheckStatus::Pending,
        synthesis: None,
        created_at: now.clone(),
        updated_at: now,
    };
    let db = state.lock_db()?;
    super::save_release_check(&db, &check)?;
    Ok(Json(check))
}

/// Projects a Release Check status from its attached runs.
pub(crate) fn release_check_status(check: &ReleaseCheck, runs: &[StoredRun]) -> ReleaseCheckStatus {
    let attached = attached_runs(check, runs);
    if check.run_ids.is_empty() {
        return ReleaseCheckStatus::Pending;
    }
    if attached.len() != check.run_ids.len() {
        return ReleaseCheckStatus::Running;
    }
    if attached.iter().any(|stored| {
        stored.run.review_decision == Some(super::ReviewDecision::Block)
            || stored.run.status == RunStatus::Blocked
    }) {
        return ReleaseCheckStatus::Blocked;
    }
    if attached
        .iter()
        .any(|stored| matches!(stored.run.status, RunStatus::Failed | RunStatus::Stopped))
    {
        return ReleaseCheckStatus::Failed;
    }
    if attached.iter().any(|stored| {
        matches!(
            stored.run.status,
            RunStatus::Initializing | RunStatus::Running
        )
    }) {
        return ReleaseCheckStatus::Running;
    }
    ReleaseCheckStatus::Ready
}

/// Normalizes and validates selected flow ids.
fn normalize_ids(ids: Vec<String>, error: &str) -> Result<Vec<String>, super::ApiError> {
    let ids = ids
        .into_iter()
        .map(|id| id.trim().to_string())
        .filter(|id| !id.is_empty())
        .collect::<Vec<_>>();
    if ids.is_empty() {
        return Err(super::ApiError::BadRequest(error.to_string()));
    }
    Ok(ids)
}

/// Normalizes optional attached run ids.
fn normalize_optional_ids(ids: Vec<String>) -> Vec<String> {
    ids.into_iter()
        .map(|id| id.trim().to_string())
        .filter(|id| !id.is_empty())
        .collect()
}

fn attached_runs<'run>(check: &ReleaseCheck, runs: &'run [StoredRun]) -> Vec<&'run StoredRun> {
    check
        .run_ids
        .iter()
        .filter_map(|run_id| runs.iter().find(|stored| stored.run.id == *run_id))
        .collect::<Vec<_>>()
}
