use serde_json::Value;

use super::{normalized_system_id, ApiError, CreateReportRequest, Report, UpdateReportRequest};

/// Builds a validated Report from a create request and caller-supplied identity values.
pub(crate) fn report_for_create_request(
    request: CreateReportRequest,
    id: String,
    now: String,
) -> Result<Report, ApiError> {
    validate_report_fields(&request.name, &request.template)?;
    Ok(Report {
        id,
        system_id: normalized_system_id(&request.system_id)?,
        name: request.name.trim().to_string(),
        description: trimmed_optional(request.description),
        template: request.template,
        created_at: now.clone(),
        updated_at: now,
        deleted_at: None,
    })
}

/// Validates a Report update request before persistence.
pub(crate) fn validate_report_update(request: &UpdateReportRequest) -> Result<(), ApiError> {
    validate_report_fields(&request.name, &request.template)
}

/// Validates the Report fields shared by create and update requests.
fn validate_report_fields(name: &str, template: &Value) -> Result<(), ApiError> {
    if name.trim().is_empty()
        || !template.is_object()
        || template.as_object().is_some_and(serde_json::Map::is_empty)
    {
        return Err(ApiError::BadRequest(
            "name and template are required".to_string(),
        ));
    }
    Ok(())
}

/// Trims nonempty optional text and discards whitespace-only values.
pub(crate) fn trimmed_optional(value: Option<String>) -> Option<String> {
    value.and_then(|value| (!value.trim().is_empty()).then(|| value.trim().to_string()))
}
