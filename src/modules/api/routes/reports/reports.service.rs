use axum::http::HeaderMap;
use super::{
    can_view_system, normalized_system_id, now_iso, require_system_action, ApiError, AppState, Uuid,
};
pub(crate) use super::reports_contracts::{CreateReportRequest, Report, UpdateReportRequest};
pub(crate) use super::reports_validation::{
    report_for_create_request, trimmed_optional, validate_report_update,
};
use crate::modules::api::service::flows_route_service::access_policy::SystemAction;

/// Lists active Reports that the principal can view through their owning System.
pub(crate) async fn list_reports(
    state: &AppState,
    headers: &HeaderMap,
) -> Result<Vec<Report>, ApiError> {
    let reports = state.with_db(super::load_reports)?;
    let mut visible = Vec::new();
    for report in reports {
        if can_view_system(state, headers, &report.system_id).await? {
            visible.push(report);
        }
    }
    Ok(visible)
}

/// Creates a report template after authorizing edits to its owning System.
pub(crate) async fn create_report(
    state: &AppState,
    headers: &HeaderMap,
    request: CreateReportRequest,
) -> Result<Report, ApiError> {
    let system_id = normalized_system_id(&request.system_id)?;
    require_system_action(state, headers, &system_id, SystemAction::ManageReports).await?;
    let now = now_iso();
    let report = report_for_create_request(request, Uuid::new_v4().to_string(), now)?;
    state.with_db(|db| super::save_report(db, &report))?;
    Ok(report)
}

/// Reads one active report template after System-scoped authorization.
pub(crate) async fn get_report(
    state: &AppState,
    headers: &HeaderMap,
    report_id: &str,
) -> Result<Report, ApiError> {
    load_authorized_report(state, headers, report_id, SystemAction::ViewReport).await
}

/// Replaces one active report template after System-scoped authorization.
pub(crate) async fn update_report(
    state: &AppState,
    headers: &HeaderMap,
    report_id: &str,
    request: UpdateReportRequest,
) -> Result<Report, ApiError> {
    validate_report_update(&request)?;
    let mut report =
        load_authorized_report(state, headers, report_id, SystemAction::ManageReports).await?;
    report.name = request.name.trim().to_string();
    report.description = trimmed_optional(request.description);
    report.template = request.template;
    report.updated_at = now_iso();
    state.with_db(|db| super::save_report(db, &report))?;
    Ok(report)
}

/// Soft-deletes one report template while retaining it for auditability.
pub(crate) async fn delete_report(
    state: &AppState,
    headers: &HeaderMap,
    report_id: &str,
) -> Result<Report, ApiError> {
    let mut report =
        load_authorized_report(state, headers, report_id, SystemAction::ManageReports).await?;
    let deleted_at = now_iso();
    report.updated_at.clone_from(&deleted_at);
    report.deleted_at = Some(deleted_at);
    state.with_db(|db| super::save_report(db, &report))?;
    Ok(report)
}

/// Performs the `load_authorized_report` internal operation.
async fn load_authorized_report(
    state: &AppState,
    headers: &HeaderMap,
    report_id: &str,
    action: SystemAction,
) -> Result<Report, ApiError> {
    let report =
        state.with_db(|db| super::load_report(db, report_id)?.ok_or(ApiError::NotFound))?;
    require_system_action(state, headers, &report.system_id, action).await?;
    Ok(report)
}

#[cfg(test)]
#[path = "reports.service_tests.rs"]
mod tests;
