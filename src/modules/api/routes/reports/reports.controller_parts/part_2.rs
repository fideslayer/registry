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
