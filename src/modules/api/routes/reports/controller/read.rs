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
