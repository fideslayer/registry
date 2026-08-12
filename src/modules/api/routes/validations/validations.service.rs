use super::{
    ApiError, AppState, CreateValidationRequest, RunStatus, StoredRun, Validation, ValidationStatus,
};

/// Loads validations with current run status and synthesis projections.
pub(crate) fn list_validations(state: &AppState) -> Result<Vec<Validation>, ApiError> {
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
    Ok(checks)
}

/// Validates and persists a new validation.
pub(crate) fn create_validation(
    state: &AppState,
    request: CreateValidationRequest,
) -> Result<Validation, ApiError> {
    let check = validation_for_create_request(request)?;
    let mut db = state.lock_db()?;
    super::save_validation(&mut db, &check)?;
    Ok(check)
}

/// Builds a normalized pending validation from a create request.
pub(crate) fn validation_for_create_request(
    request: CreateValidationRequest,
) -> Result<Validation, ApiError> {
    let environment_key = request.environment_key.trim().to_string();
    if environment_key.is_empty() {
        return Err(ApiError::BadRequest(
            "validation requires a system environment".to_string(),
        ));
    }
    let flow_ids = normalize_ids(request.flow_ids, "validation requires at least one flow")?;
    let run_ids = normalize_optional_ids(request.run_ids);
    let now = super::now_iso();
    Ok(Validation {
        id: super::Uuid::new_v4().to_string(),
        change_context: request.change_context,
        environment_key,
        flow_ids,
        run_ids,
        status: ValidationStatus::Pending,
        synthesis: None,
        created_at: now.clone(),
        updated_at: now,
    })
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
fn normalize_ids(ids: Vec<String>, error: &str) -> Result<Vec<String>, ApiError> {
    let ids = ids
        .into_iter()
        .map(|id| id.trim().to_string())
        .filter(|id| !id.is_empty())
        .collect::<Vec<_>>();
    if ids.is_empty() {
        return Err(ApiError::BadRequest(error.to_string()));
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn create_request_normalizes_validation_inputs() {
        let validation = validation_for_create_request(CreateValidationRequest {
            change_context: serde_json::json!({ "summary": "Checkout report" }),
            environment_key: " staging ".to_string(),
            flow_ids: vec![" flow-1 ".to_string(), String::new()],
            run_ids: vec![" run-1 ".to_string(), " ".to_string()],
        })
        .unwrap();

        assert_eq!(validation.environment_key, "staging");
        assert_eq!(validation.flow_ids, vec!["flow-1"]);
        assert_eq!(validation.run_ids, vec!["run-1"]);
        assert_eq!(validation.status, ValidationStatus::Pending);
    }

    #[test]
    fn create_request_requires_environment_and_flows() {
        let request = CreateValidationRequest {
            change_context: serde_json::json!({}),
            environment_key: " ".to_string(),
            flow_ids: Vec::new(),
            run_ids: Vec::new(),
        };

        assert!(validation_for_create_request(request)
            .unwrap_err()
            .to_string()
            .contains("system environment"));
    }
}
