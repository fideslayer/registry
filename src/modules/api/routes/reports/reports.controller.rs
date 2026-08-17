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

/// Utoipa-derived `OpenAPI` contract for the System-owned Report endpoints.
#[derive(utoipa::OpenApi)]
#[openapi(
    paths(list_reports, create_report, get_report, update_report, delete_report),
    components(schemas(Report, CreateReportRequest, UpdateReportRequest))
)]
pub(crate) struct ReportOpenApi;

/// Lists report templates visible through their owning Systems.
#[utoipa::path(
    get,
    path = "/api/v1/reports",
    responses((status = 200, description = "Visible report templates", body = [Report]))
)]
pub(crate) async fn list_reports(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
) -> Result<Json<Vec<Report>>, ApiError> {
    Ok(Json(list_reports_service(&state, &headers).await?))
}

/// Creates a standalone System-owned report template.
#[utoipa::path(
    post,
    path = "/api/v1/reports",
    request_body = CreateReportRequest,
    responses((status = 200, description = "Created report template", body = Report))
)]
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
#[utoipa::path(
    get,
    path = "/api/v1/reports/{report_id}",
    params(("report_id" = String, Path, description = "Persisted Report identifier")),
    responses(
        (status = 200, description = "Report template", body = Report),
        (status = 404, description = "Report not found")
    )
)]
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
#[utoipa::path(
    put,
    path = "/api/v1/reports/{report_id}",
    params(("report_id" = String, Path, description = "Persisted Report identifier")),
    request_body = UpdateReportRequest,
    responses(
        (status = 200, description = "Updated report template", body = Report),
        (status = 404, description = "Report not found")
    )
)]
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
#[utoipa::path(
    delete,
    path = "/api/v1/reports/{report_id}",
    params(("report_id" = String, Path, description = "Persisted Report identifier")),
    responses(
        (status = 200, description = "Soft-deleted report template", body = Report),
        (status = 404, description = "Report not found")
    )
)]
pub(crate) async fn delete_report(
    State(state): State<Arc<AppState>>,
    AxumPath(report_id): AxumPath<String>,
    headers: HeaderMap,
) -> Result<Json<Report>, ApiError> {
    Ok(Json(
        delete_report_service(&state, &headers, &report_id).await?,
    ))
}
