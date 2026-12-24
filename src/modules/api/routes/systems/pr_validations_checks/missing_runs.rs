//! Starts a Run for each planned Flow of a commit that has no Run yet.
use std::sync::Arc;

use axum::{
    extract::{Path, Query, State},
    http::HeaderMap,
    Json,
};
use serde::Serialize;

use super::{
    commit_pull::open_pull_with_head, head_sha::valid_head_sha, service::Lookup, PrValidation,
    PrValidationQuery,
};
use crate::modules::api::service::runs_lifecycle_service::create_manual_run_for_flow;
use crate::modules::api::service::{
    flows_route_service::access_policy::SystemAction,
    github_app_auth::{github_app_config, GithubAppConfig},
    normalized_system_id, require_system_action,
    systems_service::pr_validations::service::{
        ambiguous_commit, candidate_links, commit_verdict, too_many_repositories,
        MAX_ASKED_REPOSITORIES,
    },
    systems_service::system_github_repository::SystemGithubRepository,
    ApiError, AppState, CoverageStatus, CreateRunForFlowRequest, RunGithubContext,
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
/// A linked repository without a Run still counts when GitHub has one open pull request with the
/// commit as its head, so two repositories that have the commit are ambiguous. Such a repository
/// has no plan to start Runs from, so it never gives a result by itself.
pub(crate) async fn linked_verdict(
    state: &AppState,
    app: Option<&GithubAppConfig>,
    system_id: &str,
    sha: &str,
    repository_id: Option<&str>,
) -> Result<Option<(SystemGithubRepository, PrValidation)>, ApiError> {
    let mut recorded: Vec<(SystemGithubRepository, Option<PrValidation>)> = Vec::new();
    let mut unrecorded = Vec::new();
    for link in candidate_links(state, system_id, repository_id)? {
        match commit_verdict(state, system_id, &link.repository, &link.repository_id, sha, None, None)? {
            Lookup::Found(validation) => recorded.push((link, Some(validation))),
            Lookup::NotApplicable(_) => recorded.push((link, None)),
            _ => unrecorded.push(link),
        }
    }
    if app.is_some() && unrecorded.len() > MAX_ASKED_REPOSITORIES {
        return Err(too_many_repositories());
    }
    for link in unrecorded {
        let pull = open_pull_with_head(state, app, &link.repository, &link.repository_id, sha).await;
        if pull.is_some() {
            recorded.push((link, None));
        }
    }
    let names: Vec<&str> = recorded.iter().map(|(link, _)| link.repository.as_str()).collect();
    if names.len() > 1 {
        return Err(ambiguous_commit(&names));
    }
    Ok(recorded.pop().and_then(|(link, validation)| Some((link, validation?))))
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
    let app = github_app_config();
    let (link, validation) = linked_verdict(&state, app, &system_id, sha, repository_id)
        .await?
        .ok_or(ApiError::NotFound)?;
    let pull_request = validation.pull_request.ok_or(ApiError::NotFound)?;
    let mut started = Vec::new();
    for row in validation.coverage {
        let (Some(flow_id), CoverageStatus::NotChecked, None) =
            (row.flow_id, row.status, row.run_id)
        else {
            continue;
        };
        let request = CreateRunForFlowRequest {
            environment: None,
            github: Some(RunGithubContext {
                repository_id: link.repository_id.clone(),
                repository: pull_request.repository.clone(),
                pr_number: pull_request.number,
                head_sha: sha.to_string(),
                pr_title: pull_request.title.clone(),
            }),
        };
        let run = create_manual_run_for_flow(&state, &headers, flow_id.clone(), Some(request)).await?;
        started.push(StartedRun { flow_id, run_id: run.id });
    }
    Ok(Json(StartedRuns { started }))
}
