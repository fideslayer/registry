use crate::modules::api::service::{ApiError, Report};

#[cfg(test)]
#[path = "flows.shared_tests.rs"]
mod tests;

#[path = "flows.access.rs"]
/// Provides internal `access_policy` behavior.
pub(crate) mod access_policy;

#[path = "flowchart.rs"]
pub(crate) mod flowchart;

/// Browser-rendered small-screen instruction validation.
#[path = "instructions_budget.rs"]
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
