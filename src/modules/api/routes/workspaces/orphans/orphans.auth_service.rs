use std::collections::HashSet;

use axum::http::{HeaderMap, StatusCode};
use serde::{Deserialize, Serialize};

use crate::modules::api::service::{ApiError, AppState};

/// Ids per Auth Service call; its route takes at most 500.
const CHUNK: usize = 200;

/// How long all the Auth Service calls of one run may take before the run stops, the checks before the
/// delete and the one before each delete together. One call is also limited by `ASK_TIMEOUT`.
pub(super) const RUN_DEADLINE: std::time::Duration = std::time::Duration::from_secs(120);

/// How long one Auth Service call may take before the run stops with a 502.
const ASK_TIMEOUT: std::time::Duration = std::time::Duration::from_secs(30);

#[derive(Serialize)]
/// Body of the Auth Service existence call.
struct ExistenceRequest<'ids> {
    /// The Workspace ids to look up.
    workspace_ids: &'ids [String],
}

#[derive(Deserialize)]
/// Answer of the Auth Service existence call.
struct ExistenceResponse {
    /// One entry per requested id.
    workspaces: Vec<Existence>,
}

#[derive(Deserialize)]
/// Whether one Workspace id still exists in Auth Service.
struct Existence {
    /// The id that was asked about.
    workspace_id: String,
    /// True when the Workspace row exists, archived or not.
    exists: bool,
}

/// Returns the ids that Auth Service says do not exist, in the order given.
///
/// Fails closed: a failed call, a bad status or an id with no answer is an error, so the caller
/// deletes nothing on a doubt.
pub(super) async fn missing_in_auth_service(
    state: &AppState,
    ids: &[String],
    deadline: std::time::Instant,
) -> Result<Vec<String>, ApiError> {
    let mut existing = HashSet::new();
    for chunk in ids.chunks(CHUNK) {
        let left = deadline.saturating_duration_since(std::time::Instant::now());
        if left.is_zero() {
            return Err(ApiError::cleanup(
                StatusCode::BAD_GATEWAY,
                "bad gateway: Auth Service answered too slowly for this run. Nothing was deleted. \
                 Check Auth Service, then run the cleanup again.",
                "the existence checks passed the run deadline",
            ));
        }
        let answer = match ask(state, chunk, left.min(ASK_TIMEOUT)).await {
            Ok(answer) => answer,
            Err(error) => {
                return Err(ApiError::cleanup(
                    StatusCode::BAD_GATEWAY,
                    "bad gateway: Auth Service could not be reached or answered with an error. \
                     Nothing was deleted. Check Auth Service, then run the cleanup again.",
                    format!("Auth Service existence call failed: {}", error.without_url()),
                ));
            }
        };
        let answered: HashSet<&str> =
            answer.workspaces.iter().map(|entry| entry.workspace_id.as_str()).collect();
        if let Some(unanswered) = chunk.iter().find(|id| !answered.contains(id.as_str())) {
            return Err(ApiError::cleanup(
                StatusCode::CONFLICT,
                format!("conflict: Auth Service gave no answer for Workspace {unanswered}; nothing was deleted."),
                format!("no answer for Workspace {unanswered}"),
            ));
        }
        existing.extend(answer.workspaces.into_iter().filter(|entry| entry.exists).map(|entry| entry.workspace_id));
    }
    Ok(ids.iter().filter(|id| !existing.contains(*id)).cloned().collect())
}

/// Sends one chunk of ids to Auth Service and reads its answer.
async fn ask(
    state: &AppState,
    chunk: &[String],
    timeout: std::time::Duration,
) -> Result<ExistenceResponse, reqwest::Error> {
    let mut trace_headers = HeaderMap::new();
    crate::telemetry::inject_current_context(&mut trace_headers);
    state
        .client
        .post(format!(
            "{}/v1/service/workspaces/existence",
            state.settings.user_management.auth_service_url
        ))
        .header("X-Auth-Service-Key", &state.settings.user_management.auth_service_api_key)
        .headers(trace_headers)
        .timeout(timeout)
        .json(&ExistenceRequest { workspace_ids: chunk })
        .send()
        .await?
        .error_for_status()?
        .json::<ExistenceResponse>()
        .await
}
