use axum::{extract::Query, http::HeaderMap};

use super::{ApiError, AppState, Arc, Json, Run, State};
use crate::modules::api::service::ErrorResponse;
use crate::modules::api::service::runs_list_service::list_visible_runs;

pub(crate) use super::runs_query::ListRunsQuery;

/// List runs operation for the product API server.
#[utoipa::path(
    get,
    path = "/api/v1/runs",
    params(ListRunsQuery),
    responses(
        (status = 200, description = "Visible runs", body = [Run]),
        (status = 401, description = "Sign-in missing or rejected", body = ErrorResponse)
    )
)]
pub(crate) async fn list_runs(
    State(state): State<Arc<AppState>>,
    Query(query): Query<ListRunsQuery>,
    headers: HeaderMap,
) -> Result<Json<Vec<Run>>, ApiError> {
    Ok(Json(
        list_visible_runs(
            &state,
            &headers,
            query.system_id.as_deref(),
            query.flow_id.as_deref(),
        )
        .await?,
    ))
}
