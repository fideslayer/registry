use crate::modules::api::service::{ApiError, Report, ReportSnapshot};

#[cfg(test)]
#[path = "flows.shared_tests.rs"]
mod tests;

#[path = "flows.access.rs"]
/// Provides internal `access_policy` behavior.
pub(crate) mod access_policy;

#[path = "flowchart.rs"]
pub(crate) mod flowchart;

/// Resolves `/report:<name>` directives to exact, System-scoped Report identifiers.
pub(crate) fn resolve_report_directives(
    skill: &str,
    system_id: &str,
    reports: &[Report],
) -> Result<Vec<String>, ApiError> {
    let mut report_ids = Vec::new();
    for directive in skill
        .lines()
        .filter_map(|line| line.trim_start().strip_prefix("/report:"))
    {
        let name = directive.trim();
        if name.is_empty() {
            return Err(ApiError::BadRequest(
                "report directives must name one active Report".to_string(),
            ));
        }
        let matches = reports
            .iter()
            .filter(|report| report.system_id == system_id && report.name.trim() == name)
            .collect::<Vec<_>>();
        let [report] = matches.as_slice() else {
            return Err(ApiError::BadRequest(
                "report directives must name exactly one active Report in the Flow System"
                    .to_string(),
            ));
        };
        if !report_ids.contains(&report.id) {
            report_ids.push(report.id.clone());
        }
    }
    Ok(report_ids)
}

/// Resolves the complete effective Report configuration for an immutable Flow version.
pub(crate) fn resolve_flow_reports(
    skill: &str,
    manual_report_ids: &[String],
    system_id: &str,
    reports: &[Report],
) -> Result<(Vec<String>, Vec<ReportSnapshot>), ApiError> {
    let mut report_ids = manual_report_ids.to_vec();
    for report_id in resolve_report_directives(skill, system_id, reports)? {
        if !report_ids.contains(&report_id) {
            report_ids.push(report_id);
        }
    }
    validate_report_ids(&report_ids, system_id, reports)?;
    let snapshots = report_ids
        .iter()
        .filter_map(|report_id| reports.iter().find(|report| report.id == *report_id))
        .map(ReportSnapshot::from)
        .collect();
    Ok((report_ids, snapshots))
}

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
