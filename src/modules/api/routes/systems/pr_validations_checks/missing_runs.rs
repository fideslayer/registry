//! Starts a Run for each planned Flow of a commit that has no Run yet.
use std::sync::Arc;

use axum::{
    extract::{Path, Query, State},
    http::HeaderMap,
    Json,
};
use serde::Serialize;

use super::{head_sha::valid_head_sha, service::Lookup, PrValidation, PrValidationQuery};
use crate::modules::api::service::github_app_checks::publish_pr_check;
use crate::modules::api::service::{
    flows_route_service::access_policy::SystemAction, load_flow, normalized_system_id,
    require_system_action, required_flow_system_id, save_ready_run,
    systems_service::pr_validations::service::{ambiguous_commit, candidate_links, commit_verdict},
    systems_service::system_github_repository::SystemGithubRepository, ApiError, AppState,
    CoverageStatus, CreateRunOptions, RunGithubContext,
};

/// One Run that the request started.
#[derive(Debug, Serialize, utoipa::ToSchema)]
pub(crate) struct StartedRun {
    /// Flow the Run checks.
    pub(crate) flow_id: String,
    /// The new ready Run.
    pub(crate) run_id: String,
}

/// Runs started for the planned Flows that had no Run for the commit.
#[derive(Debug, Serialize, utoipa::ToSchema)]
pub(crate) struct StartedRuns {
    /// Empty when nothing was missing.
    pub(crate) started: Vec<StartedRun>,
}

/// Finds the linked repository whose Runs record the commit, with the verdict of those Runs.
fn linked_verdict(
    state: &AppState,
    system_id: &str,
    sha: &str,
    repository_id: Option<&str>,
) -> Result<Option<(SystemGithubRepository, PrValidation)>, ApiError> {
    let mut found = None;
    for link in candidate_links(state, system_id, repository_id)? {
        let (name, id) = (&link.repository, &link.repository_id);
        if let Lookup::Found(validation) = commit_verdict(state, system_id, name, id, sha, None, None)? {
            if found.is_some() {
                return Err(ambiguous_commit());
            }
            found = Some((link, validation));
        }
    }
    Ok(found)
}

/// Starts a Run, with the pull request of the commit, for each planned Flow that has none.
#[utoipa::path(
    post,
    path = "/api/v1/systems/{system_id}/pr-validations/missing-runs",
    params(
        ("system_id" = String, Path, description = "Persisted System identifier"),
        PrValidationQuery
    ),
    responses(
        (status = 200, description = "Runs started; empty when nothing was missing", body = StartedRuns),
        (status = 400, description = "Invalid System identifier or commit, or more than one linked repository has the commit and `repository_id` is missing"),
        (status = 404, description = "Repository not linked, or no Run records the commit")
    )
)]
pub(crate) async fn start_missing_runs(
    State(state): State<Arc<AppState>>,
    Path(system_id): Path<String>,
    Query(query): Query<PrValidationQuery>,
    headers: HeaderMap,
) -> Result<Json<StartedRuns>, ApiError> {
    let system_id = normalized_system_id(&system_id)?;
    let sha = query.sha.as_deref().filter(|sha| valid_head_sha(sha)).ok_or_else(|| {
        ApiError::BadRequest("sha must be 40 lowercase hexadecimal characters".to_string())
    })?;
    require_system_action(&state, &headers, &system_id, SystemAction::TriggerRun).await?;
    let repository_id = query.repository_id.as_deref();
    let (link, validation) =
        linked_verdict(&state, &system_id, sha, repository_id)?.ok_or(ApiError::NotFound)?;
    let pull_request = validation.pull_request.ok_or(ApiError::NotFound)?;
    let mut started = Vec::new();
    let mut create = |flow_id: String| -> Result<(), ApiError> {
        let flow = state.with_db(|db| load_flow(db, &flow_id)?.ok_or(ApiError::NotFound))?;
        // The caller was authorized for this System only.
        if normalized_system_id(required_flow_system_id(&flow)?)? != system_id {
            return Err(ApiError::NotFound);
        }
        let github = RunGithubContext {
            repository_id: link.repository_id.clone(),
            repository: pull_request.repository.clone(),
            pr_number: pull_request.number,
            head_sha: sha.to_string(),
            pr_title: pull_request.title.clone(),
        };
        github.validate()?;
        let options = CreateRunOptions { environment: None, github: Some(github) };
        let run_id = save_ready_run(&state, &flow, options)?.run.id;
        started.push(StartedRun { flow_id, run_id });
        Ok(())
    };
    let created = validation.coverage.into_iter().try_for_each(|row| {
        match (row.flow_id, row.status, row.run_id) {
            (Some(flow_id), CoverageStatus::NotChecked, None) => create(flow_id),
            _ => Ok(()),
        }
    });
    // One update for the commit, also when a later Run failed to start.
    if let Some(first) = started.first() {
        publish_pr_check(&state, &first.run_id);
    }
    created?;
    Ok(Json(StartedRuns { started }))
}
