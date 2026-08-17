use axum::http::HeaderMap;

use super::{
    ApiError, AppState, Arc, AxumPath, CreateReportRequest, Json, Report, State,
    UpdateReportRequest,
};
use crate::modules::api::service::reports_service::{
    create_report as create_report_service, delete_report as delete_report_service,
    get_report as get_report_service, list_reports as list_reports_service,
    update_report as update_report_service,
};

/// Lists report templates visible through their owning Systems.
pub(crate) async fn list_reports(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
) -> Result<Json<Vec<Report>>, ApiError> {
    Ok(Json(list_reports_service(&state, &headers).await?))
}

/// Creates a standalone System-owned report template.
pub(crate) async fn create_report(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Json(request): Json<CreateReportRequest>,
) -> Result<Json<Report>, ApiError> {
    Ok(Json(
        create_report_service(&state, &headers, request).await?,
    ))
}

/// Reads one active report template.
pub(crate) async fn get_report(
    State(state): State<Arc<AppState>>,
    AxumPath(report_id): AxumPath<String>,
    headers: HeaderMap,
) -> Result<Json<Report>, ApiError> {
    Ok(Json(
        get_report_service(&state, &headers, &report_id).await?,
    ))
}

/// Replaces the editable content of a report template.
pub(crate) async fn update_report(
    State(state): State<Arc<AppState>>,
    AxumPath(report_id): AxumPath<String>,
    headers: HeaderMap,
    Json(request): Json<UpdateReportRequest>,
) -> Result<Json<Report>, ApiError> {
    Ok(Json(
        update_report_service(&state, &headers, &report_id, request).await?,
    ))
}

/// Soft-deletes a report template while retaining its audit record.
pub(crate) async fn delete_report(
    State(state): State<Arc<AppState>>,
    AxumPath(report_id): AxumPath<String>,
    headers: HeaderMap,
) -> Result<Json<Report>, ApiError> {
    Ok(Json(
        delete_report_service(&state, &headers, &report_id).await?,
    ))
}
