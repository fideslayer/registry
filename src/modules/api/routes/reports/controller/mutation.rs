/// Creates a standalone System-owned report template.
#[utoipa::path(
    post,
    path = "/api/v1/reports",
    request_body = CreateReportRequest,
    responses((status = 200, description = "Created report template", body = CreatedReportResponse))
)]
pub(crate) async fn create_report(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Json(request): Json<CreateReportRequest>,
) -> Result<Json<CreatedReportResponse>, ApiError> {
    let (report, origin) = create_report_service(&state, &headers, request).await?;
    Ok(Json(CreatedReportResponse { report, origin }))
}

/// A created report template with how the request that created it arrived.
#[derive(serde::Serialize, utoipa::ToSchema)]
pub(crate) struct CreatedReportResponse {
    /// The created report template, flattened so existing clients keep the same fields.
    #[serde(flatten)]
    pub(crate) report: Report,
    /// How the create request arrived.
    pub(crate) origin: crate::modules::api::action_origin::WriteOrigin,
}

/// Replaces the editable content of a report template.
#[utoipa::path(
    put,
    path = "/api/v1/reports/{report_id}",
    params(("report_id" = String, Path, description = "Persisted Report identifier")),
    request_body = UpdateReportRequest,
    responses((status = 200, description = "Updated report template", body = Report))
)]
pub(crate) async fn update_report(
    State(state): State<Arc<AppState>>,
    AxumPath(report_id): AxumPath<String>,
    headers: HeaderMap,
    Json(request): Json<UpdateReportRequest>,
) -> Result<Json<Report>, ApiError> {
    Ok(Json(update_report_service(&state, &headers, &report_id, request).await?))
}

/// Soft-deletes a report template while retaining its audit record.
#[utoipa::path(
    delete,
    path = "/api/v1/reports/{report_id}",
    params(("report_id" = String, Path, description = "Persisted Report identifier")),
    responses((status = 200, description = "Soft-deleted report template", body = Report))
)]
pub(crate) async fn delete_report(
    State(state): State<Arc<AppState>>,
    AxumPath(report_id): AxumPath<String>,
    headers: HeaderMap,
) -> Result<Json<Report>, ApiError> {
    Ok(Json(delete_report_service(&state, &headers, &report_id).await?))
}
