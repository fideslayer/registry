use std::collections::HashSet;
use std::sync::Arc;

use axum::{
    extract::{Path, State},
    http::HeaderMap,
    Json,
};

use super::facts::{self, tagged};
use super::rerun_types::{RerunResponse, StartedRun};
use super::store;
use crate::modules::api::service::flows_route_service::access_policy::SystemAction;
use crate::modules::api::service::{
    create_stored_run_for_flow, normalized_system_id, require_system_action, ApiError, AppState,
    CreateRunOptions, RunGithubContext,
};

/// Starts a new Run of the area's Flow for each pull request head that an earlier Go missed.
#[utoipa::path(
    post,
    path = "/api/v1/systems/{system_id}/miss-reviews/{miss_id}/rerun",
    params(
        ("system_id" = String, Path, description = "Persisted System identifier"),
        ("miss_id" = String, Path, description = "Miss report identifier")
    ),
    responses(
        (status = 200, description = "Runs started", body = RerunResponse),
        (status = 404, description = "Report not found"),
        (status = 409, description = "No Flow tagged with the area kind yet; apply add_flow first")
    )
)]
pub(crate) async fn rerun_miss_review(
    State(state): State<Arc<AppState>>,
    Path((system_id, miss_id)): Path<(String, String)>,
    headers: HeaderMap,
) -> Result<Json<RerunResponse>, ApiError> {
    let system_id = normalized_system_id(&system_id)?;
    require_system_action(&state, &headers, &system_id, SystemAction::TriggerRun).await?;
    Ok(Json(rerun(&state, &system_id, &miss_id).await?))
}

/// Starts the Runs and lists them.
pub(super) async fn rerun(
    state: &std::sync::Arc<AppState>,
    system_id: &str,
    miss_id: &str,
) -> Result<RerunResponse, ApiError> {
    let report = store::load(state, system_id, miss_id)?;
    let (runs, flows) = facts::load(state, system_id)?;
    let flow = flows.iter().find(|flow| tagged(flow, report.area_kind));
    let flow = flow.ok_or_else(|| ApiError::Conflict("no Flow covers this area; apply add_flow first".to_string()))?;
    let affected: HashSet<&str> = report.affected_runs.iter().map(|run| run.run_id.as_str()).collect();
    let mut seen = HashSet::new();
    let mut started = Vec::new();
    for go in runs.iter().filter(|go| affected.contains(go.stored.run.id.as_str())) {
        let (Some(number), Some(sha), Some((repository_id, repository))) =
            (go.pr_number, &go.head_sha, &go.repository)
        else {
            continue;
        };
        if !seen.insert((number, sha.clone())) {
            continue;
        }
        let github = RunGithubContext {
            repository_id: repository_id.clone(),
            repository: repository.clone(),
            pr_number: u64::try_from(number).map_err(|_ignored| {
                ApiError::Serde(<serde_json::Error as serde::de::Error>::custom("stored pull request number"))
            })?,
            head_sha: sha.clone(),
            pr_title: None,
        };
        github.validate().map_err(|_caller_error| {
            ApiError::Serde(<serde_json::Error as serde::de::Error>::custom("stored GitHub context"))
        })?;
        let options = CreateRunOptions { environment: None, github: Some(github) };
        let stored = create_stored_run_for_flow(state, flow, options).await?;
        started.push(StartedRun { run_id: stored.run.id, pr_number: number });
    }
    Ok(RerunResponse { started })
}
