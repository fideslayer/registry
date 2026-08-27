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
