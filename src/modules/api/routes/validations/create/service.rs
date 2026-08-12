use super::{ApiError, AppState, CreateValidationRequest, Validation, ValidationStatus};
use crate::modules::api::service::validations_shared::{normalize_ids, normalize_optional_ids};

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

#[cfg(test)]
#[path = "service_tests.rs"]
mod tests;
