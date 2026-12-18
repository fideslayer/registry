use super::{
    ApiError, AppState, Arc, AxumPath, Bytes, CreateRunForFlowRequest, HeaderMap, Json, Run, State,
};
use crate::modules::api::service::runs_lifecycle_service::create_manual_run_for_flow;

/// Creates a ready manual Run for a Flow after parsing the optional request body.
#[utoipa::path(
    post,
    path = "/api/v1/flows/{flow_id}/runs",
    params(("flow_id" = String, Path, description = "Persisted Flow identifier")),
    request_body = Option<CreateRunForFlowRequest>,
    responses((status = 200, description = "Created ready manual Run", body = Run))
)]
pub(crate) async fn create_run_for_flow(
    State(state): State<Arc<AppState>>,
    AxumPath(flow_id): AxumPath<String>,
    headers: HeaderMap,
    body: Bytes,
) -> Result<Json<Run>, ApiError> {
    let request = if body.is_empty() {
        None
    } else {
        Some(
            serde_json::from_slice::<CreateRunForFlowRequest>(&body).map_err(|error| {
                ApiError::BadRequest(format!("invalid create-run-for-flow request: {error}"))
            })?,
        )
    };
    Ok(Json(
        create_manual_run_for_flow(&state, &headers, flow_id, request).await?,
    ))
}
