use axum::http::{HeaderMap, header::HeaderName};

use super::{ApiError, AppState, Arc, Flow, Json, State};
use crate::modules::api::service::ErrorResponse;
use crate::modules::api::service::flows_list_service::list_visible_flows;
use crate::modules::api::service::mcp_precondition::discovery_headers;

/// Lists flows visible to the request principal.
#[utoipa::path(
    get,
    path = "/api/v1/flows",
    responses(
        (status = 200, description = "Visible flows", body = [Flow]),
        (status = 401, description = "Sign-in missing or rejected", body = ErrorResponse)
    )
)]
pub(crate) async fn list_flows(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
) -> Result<(HeaderMap, Json<Vec<Flow>>), ApiError> {
    let flows = list_visible_flows(&state, &headers).await?;
    let mut response_headers = HeaderMap::new();
    if let Some((token, expires_at)) = discovery_headers(&state, &headers, &flows) {
        response_headers.insert(
            HeaderName::from_static("x-fideslayer-discovery-token"),
            token,
        );
        response_headers.insert(
            HeaderName::from_static("x-fideslayer-discovery-expires-at"),
            expires_at,
        );
    }
    Ok((response_headers, Json(flows)))
}

#[cfg(test)]
#[path = "controller_tests.rs"]
mod tests;
