use axum::http::HeaderMap;

use super::{
    AppState, CreateReportRequest, Report, WriteOrigin, ApiError, normalized_system_id,
    require_system_action_origin, SystemAction, now_iso, report_for_create_request, Uuid,
    record_origin, RecordType,
};

/// Creates a report template after authorizing edits to its owning System, and records the origin.
pub(crate) async fn create_report(
    state: &AppState,
    headers: &HeaderMap,
    request: CreateReportRequest,
) -> Result<(Report, WriteOrigin), ApiError> {
    let system_id = normalized_system_id(&request.system_id)?;
    let (origin, subject) =
        require_system_action_origin(state, headers, &system_id, SystemAction::ManageReports)
            .await?;
    let now = now_iso();
    let report = report_for_create_request(request, Uuid::new_v4().to_string(), now)?;
    state.with_db(|db| crate::modules::api::service::save_report(db, &report))?;
    record_origin(state, RecordType::Report, &report.id, &subject, &origin, &report.created_at)?;
    Ok((report, origin))
}
