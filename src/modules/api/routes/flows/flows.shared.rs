use crate::modules::api::service::{ApiError, Report};

#[cfg(test)]
#[path = "flows.shared_tests.rs"]
mod tests;

/// Rejects blank Flow instructions shared by create, update, and import content paths.
pub(crate) fn require_flow_instructions(instructions: &str) -> Result<(), ApiError> {
    if instructions.trim().is_empty() {
        return Err(ApiError::BadRequest("instructions is required".to_string()));
    }
    Ok(())
}

/// Trims and rejects a blank Flow name shared by create, update, and import content paths.
pub(crate) fn normalized_flow_name(name: &str) -> Result<String, ApiError> {
    let trimmed = name.trim();
    if trimmed.is_empty() {
        return Err(ApiError::BadRequest("name is required".to_string()));
    }
    Ok(trimmed.to_string())
}

#[path = "content/content.rs"]
/// Provides the shared Flow content constructor/application layer.
pub(crate) mod content;

#[path = "access/access.rs"]
/// Provides internal `access_policy` behavior.
pub(crate) mod access_policy;

#[path = "flowchart/flowchart.rs"]
pub(crate) mod flowchart;

/// Browser-rendered small-screen instruction validation.
#[path = "instructions_budget/budget.rs"]
pub(crate) mod instructions_budget;

/// Rejects report links that are unavailable or owned by a different System.
pub(crate) fn validate_report_ids(
    report_ids: &[String],
    system_id: &str,
    reports: &[Report],
) -> Result<(), ApiError> {
    if report_ids.iter().all(|report_id| {
        reports
            .iter()
            .any(|report| report.id == *report_id && report.system_id == system_id)
    }) {
        Ok(())
    } else {
        Err(ApiError::BadRequest(
            "report_ids must reference active Reports owned by the Flow System".to_string(),
        ))
    }
}
