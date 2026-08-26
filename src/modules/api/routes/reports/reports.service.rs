use axum::http::HeaderMap;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::{
    can_view_system, normalized_system_id, now_iso, require_system_action, ApiError, AppState, Uuid,
};
use crate::modules::api::service::flows_route_service::access_policy::SystemAction;

#[derive(Debug, Clone, Serialize, Deserialize, utoipa::ToSchema)]
/// Reusable agent-validation template owned by one System.
pub(crate) struct Report {
    /// Stable report identifier.
    pub(crate) id: String,
    /// System that owns this standalone report template.
    pub(crate) system_id: String,
    /// Human-readable report name.
    pub(crate) name: String,
    /// Optional explanation of the validation focus.
    pub(crate) description: Option<String>,
    /// Structured agent-validation questions and evidence requirements.
    pub(crate) template: Value,
    /// Creation timestamp.
    pub(crate) created_at: String,
    /// Last update timestamp.
    pub(crate) updated_at: String,
    /// Soft-deletion timestamp, retained for auditability.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) deleted_at: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, utoipa::ToSchema)]
/// Immutable Report definition captured by a Flow version or Run.
pub(crate) struct ReportSnapshot {
    /// Stable Report identifier at the time of capture.
    pub(crate) id: String,
    /// Report name at the time of capture.
    pub(crate) name: String,
    /// Report description at the time of capture.
    pub(crate) description: Option<String>,
    /// Report template at the time of capture.
    pub(crate) template: Value,
    /// Report update timestamp at the time of capture.
    pub(crate) updated_at: String,
}

impl From<&Report> for ReportSnapshot {
    fn from(report: &Report) -> Self {
        Self {
            id: report.id.clone(),
            name: report.name.clone(),
            description: report.description.clone(),
            template: report.template.clone(),
            updated_at: report.updated_at.clone(),
        }
    }
}

#[derive(Debug, Deserialize, utoipa::ToSchema)]
/// Request for creating a System-owned report template.
pub(crate) struct CreateReportRequest {
    /// Owning System identifier.
    pub(crate) system_id: String,
    /// Report name.
    pub(crate) name: String,
    /// Optional description of the validation objective.
    pub(crate) description: Option<String>,
    /// Structured template used by agents during validation.
    pub(crate) template: Value,
}

#[derive(Debug, Deserialize, utoipa::ToSchema)]
/// Request for replacing the editable contents of a report template.
pub(crate) struct UpdateReportRequest {
    /// Report name.
    pub(crate) name: String,
    /// Optional description of the validation objective.
    pub(crate) description: Option<String>,
    /// Structured template used by agents during validation.
    pub(crate) template: Value,
}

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

/// Performs the `report_for_create_request` internal operation.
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

/// Performs the `validate_report_update` internal operation.
pub(crate) fn validate_report_update(request: &UpdateReportRequest) -> Result<(), ApiError> {
    validate_report_fields(&request.name, &request.template)
}

/// Performs the `validate_report_fields` internal operation.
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

/// Performs the `trimmed_optional` internal operation.
fn trimmed_optional(value: Option<String>) -> Option<String> {
    value.and_then(|value| (!value.trim().is_empty()).then(|| value.trim().to_string()))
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
