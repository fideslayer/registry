use axum::http::HeaderMap;
use super::{
    ApiError, AppState, Arc, AxumPath, CreateRunRequest, Json, Run, State, UpdateRunRequest,
};
use crate::modules::api::run_response::RunResponse;
use crate::modules::api::action_origin::{RecordType, WriteOrigin};
use crate::modules::api::{action_origin_actor_read as actors, action_origin_read::load_origin};
use crate::modules::api::service::runs_crud_service::{
    create_run as create_run_service, delete_run as delete_run_service, get_run as get_run_service,
    update_run as update_run_service,
};

/// Creates a Run for a persisted Flow.
#[utoipa::path(
    post,
    path = "/api/v1/runs",
    request_body = CreateRunRequest,
    responses((status = 200, description = "Created run", body = RunResponse))
)]
pub(crate) async fn create_run(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Json(request): Json<CreateRunRequest>,
) -> Result<Json<RunResponse>, ApiError> {
    let (run, origin) = create_run_service(&state, &headers, request).await?;
    let actors = state.with_db(|db| actors::load_run_actors(db, &run.id))?;
    Ok(Json(RunResponse::new(run, origin, actors)))
}

/// Reads one non-deleted Run after authorization for its owning System.
#[utoipa::path(
    get,
    path = "/api/v1/runs/{run_id}",
    params(("run_id" = String, Path, description = "Persisted Run identifier")),
    responses(
        (status = 200, description = "Run", body = RunResponse),
        (status = 404, description = "Run not found")
    )
)]
pub(crate) async fn get_run(
    State(state): State<Arc<AppState>>,
    AxumPath(run_id): AxumPath<String>,
    headers: HeaderMap,
) -> Result<Json<RunResponse>, ApiError> {
    let run = get_run_service(&state, &headers, &run_id).await?;
    let origin = state
        .with_db(|db| load_origin(db, RecordType::Run, &run_id))?
        .unwrap_or_else(WriteOrigin::unknown);
    let actors = state.with_db(|db| actors::load_run_actors(db, &run_id))?;
    let plan = state.with_db(|db| {
        crate::modules::api::service::runs_lifecycle_service::runs_plan_store::load_plan(db, &run_id)
    })?;
    Ok(Json(RunResponse::new(run, origin, actors).with_plan(plan)))
}

/// Updates the editable human-review fields of one non-deleted Run.
#[utoipa::path(
    put,
    path = "/api/v1/runs/{run_id}",
    params(("run_id" = String, Path, description = "Persisted Run identifier")),
    request_body = UpdateRunRequest,
    responses(
        (status = 200, description = "Updated run", body = Run),
        (status = 404, description = "Run not found")
    )
)]
pub(crate) async fn update_run(
    State(state): State<Arc<AppState>>,
    AxumPath(run_id): AxumPath<String>,
    headers: HeaderMap,
    Json(request): Json<UpdateRunRequest>,
) -> Result<Json<Run>, ApiError> {
    Ok(Json(
        update_run_service(&state, &headers, &run_id, request).await?,
    ))
}

/// Soft-deletes one non-deleted Run and retains its execution record.
#[utoipa::path(
    delete,
    path = "/api/v1/runs/{run_id}",
    params(("run_id" = String, Path, description = "Persisted Run identifier")),
    responses(
        (status = 200, description = "Soft-deleted run", body = Run),
        (status = 404, description = "Run not found")
    )
)]
pub(crate) async fn delete_run(
    State(state): State<Arc<AppState>>,
    AxumPath(run_id): AxumPath<String>,
    headers: HeaderMap,
) -> Result<Json<Run>, ApiError> {
    Ok(Json(delete_run_service(&state, &headers, &run_id).await?))
}
