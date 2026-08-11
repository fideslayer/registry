use super::{Json, RunStatus, StoredRun, Validation, ValidationStatus};

/// List validations operation for the product API server.
pub(crate) async fn list_validations(
    super::State(state): super::State<super::Arc<super::AppState>>,
) -> Result<Json<Vec<Validation>>, super::ApiError> {
    let mut db = state.lock_db()?;
    let runs = super::load_runs(&mut db)?;
    let flows = super::load_flows(&mut db)?;
    let checks = super::load_validations(&mut db)?
        .into_iter()
        .map(|mut check| {
            check.status = validation_status(&check, &runs);
            check.synthesis = super::validation_synthesis(&check, &runs, &flows);
            check
        })
        .collect();
    drop(db);
    Ok(Json(checks))
}

/// Create validation operation for the product API server.
pub(crate) async fn create_validation(
    super::State(state): super::State<super::Arc<super::AppState>>,
    Json(request): Json<super::CreateValidationRequest>,
) -> Result<Json<Validation>, super::ApiError> {
    let environment_key = request.environment_key.trim().to_string();
    if environment_key.is_empty() {
        return Err(super::ApiError::BadRequest(
            "validation requires a system environment".to_string(),
        ));
    }
    let flow_ids = normalize_ids(request.flow_ids, "validation requires at least one flow")?;
    let run_ids = normalize_optional_ids(request.run_ids);
    let now = super::now_iso();
    let check = Validation {
        id: super::Uuid::new_v4().to_string(),
        change_context: request.change_context,
        environment_key,
        flow_ids,
        run_ids,
        status: ValidationStatus::Pending,
        synthesis: None,
        created_at: now.clone(),
        updated_at: now,
    };
    let mut db = state.lock_db()?;
    super::save_validation(&mut db, &check)?;
    Ok(Json(check))
}

/// Projects a Validation status from its attached runs.
pub(crate) fn validation_status(check: &Validation, runs: &[StoredRun]) -> ValidationStatus {
    let attached = attached_runs(check, runs);
    if check.run_ids.is_empty() {
        return ValidationStatus::Pending;
    }
    if attached.len() != check.run_ids.len() {
        return ValidationStatus::Running;
    }
    if attached.iter().any(|stored| {
        stored.run.review_decision == Some(super::ReviewDecision::Block)
            || stored.run.status == RunStatus::Blocked
    }) {
        return ValidationStatus::Blocked;
    }
    if attached
        .iter()
        .any(|stored| matches!(stored.run.status, RunStatus::Failed | RunStatus::Stopped))
    {
        return ValidationStatus::Failed;
    }
    if attached.iter().any(|stored| {
        matches!(
            stored.run.status,
            RunStatus::Initializing | RunStatus::Running
        )
    }) {
        return ValidationStatus::Running;
    }
    ValidationStatus::Ready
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

fn attached_runs<'run>(check: &Validation, runs: &'run [StoredRun]) -> Vec<&'run StoredRun> {
    check
        .run_ids
        .iter()
        .filter_map(|run_id| runs.iter().find(|stored| stored.run.id == *run_id))
        .collect::<Vec<_>>()
}
