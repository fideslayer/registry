use super::{StartValidationRunsRequest, StartValidationRunsResponse};

/// Starts grouped manual runs through the legacy run alias.
#[expect(
    dead_code,
    reason = "legacy alias is documented for OpenAPI generation, not invoked directly"
)]
#[utoipa::path(
    post,
    path = "/api/v1/runs/start",
    request_body = StartValidationRunsRequest,
    responses((status = 200, description = "Started grouped runs", body = StartValidationRunsResponse))
)]
pub(crate) const fn start_runs_alias() {}
