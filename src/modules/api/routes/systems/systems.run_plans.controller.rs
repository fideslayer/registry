use std::sync::Arc;

use axum::{
    extract::{Path, Query, State},
    http::HeaderMap,
    Json,
};

use super::{service, CreateRunPlanRequest, RunPlan, RunPlanCommitQuery};
use crate::modules::api::service::{ApiError, AppState};

/// Writes a `planning` test plan for one pull request commit. No Run is created until approval.
#[utoipa::path(
    post,
    path = "/api/v1/systems/{system_id}/plans",
    params(("system_id" = String, Path, description = "Persisted System identifier")),
    request_body = CreateRunPlanRequest,
    responses(
        (status = 200, description = "Created planning test plan", body = RunPlan),
        (status = 400, description = "Invalid commit, Flow or steps"),
        (status = 403, description = "Caller may not trigger Runs for this System"),
        (status = 404, description = "System or Flow not found")
    )
)]
pub(crate) async fn create_run_plan(
    State(state): State<Arc<AppState>>,
    Path(system_id): Path<String>,
    headers: HeaderMap,
    Json(request): Json<CreateRunPlanRequest>,
) -> Result<Json<RunPlan>, ApiError> {
    Ok(Json(service::create_plan(&state, &headers, &system_id, request).await?))
}

/// Lists the test plans of one System for a repository identity and commit, newest first.
#[utoipa::path(
    get,
    path = "/api/v1/systems/{system_id}/plans",
    params(
        ("system_id" = String, Path, description = "Persisted System identifier"),
        RunPlanCommitQuery
    ),
    responses(
        (status = 200, description = "Test plans for the commit", body = [RunPlan]),
        (status = 404, description = "System not found")
    )
)]
pub(crate) async fn list_run_plans(
    State(state): State<Arc<AppState>>,
    Path(system_id): Path<String>,
    Query(query): Query<RunPlanCommitQuery>,
    headers: HeaderMap,
) -> Result<Json<Vec<RunPlan>>, ApiError> {
    Ok(Json(service::list_plans(&state, &headers, &system_id, &query).await?))
}

/// Reads one test plan of a System, including its status and the Runs it created.
#[utoipa::path(
    get,
    path = "/api/v1/systems/{system_id}/plans/{plan_id}",
    params(
        ("system_id" = String, Path, description = "Persisted System identifier"),
        ("plan_id" = String, Path, description = "Test plan identifier")
    ),
    responses(
        (status = 200, description = "Test plan", body = RunPlan),
        (status = 404, description = "Plan not found")
    )
)]
pub(crate) async fn get_run_plan(
    State(state): State<Arc<AppState>>,
    Path((system_id, plan_id)): Path<(String, String)>,
    headers: HeaderMap,
) -> Result<Json<RunPlan>, ApiError> {
    Ok(Json(service::get_plan(&state, &headers, &system_id, &plan_id).await?))
}

/// Approves a `planning` test plan and creates one Run per planned Flow.
#[utoipa::path(
    post,
    path = "/api/v1/systems/{system_id}/plans/{plan_id}/approve",
    params(
        ("system_id" = String, Path, description = "Persisted System identifier"),
        ("plan_id" = String, Path, description = "Test plan identifier")
    ),
    responses(
        (status = 200, description = "Approved plan with the Runs it created", body = RunPlan),
        (status = 404, description = "Plan or Flow not found"),
        (status = 409, description = "Plan is already approved"),
        (status = 422, description = "Plan approval is coming soon for this System")
    )
)]
pub(crate) async fn approve_run_plan(
    State(state): State<Arc<AppState>>,
    Path((system_id, plan_id)): Path<(String, String)>,
    headers: HeaderMap,
) -> Result<Json<RunPlan>, ApiError> {
    Ok(Json(service::approve_plan(&state, &headers, &system_id, &plan_id).await?))
}
