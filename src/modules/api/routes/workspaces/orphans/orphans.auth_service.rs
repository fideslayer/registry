use std::collections::HashSet;

use axum::http::HeaderMap;
use serde::{Deserialize, Serialize};

use crate::modules::api::service::{ApiError, AppState};

/// Ids per Auth Service call; its route takes at most 500.
const CHUNK: usize = 200;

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
) -> Result<Vec<String>, ApiError> {
    let mut existing = HashSet::new();
    for chunk in ids.chunks(CHUNK) {
        let mut trace_headers = HeaderMap::new();
        crate::telemetry::inject_current_context(&mut trace_headers);
        let answer = state
            .client
            .post(format!(
                "{}/v1/service/workspaces/existence",
                state.settings.user_management.auth_service_url
            ))
            .header("X-Auth-Service-Key", &state.settings.user_management.auth_service_api_key)
            .headers(trace_headers)
            .json(&ExistenceRequest { workspace_ids: chunk })
            .send()
            .await?
            .error_for_status()?
            .json::<ExistenceResponse>()
            .await?;
        let answered: HashSet<&str> =
            answer.workspaces.iter().map(|entry| entry.workspace_id.as_str()).collect();
        if let Some(unanswered) = chunk.iter().find(|id| !answered.contains(id.as_str())) {
            return Err(ApiError::Conflict(format!(
                "Auth Service gave no answer for Workspace {unanswered}; nothing was deleted."
            )));
        }
        existing.extend(answer.workspaces.into_iter().filter(|entry| entry.exists).map(|entry| entry.workspace_id));
    }
    Ok(ids.iter().filter(|id| !existing.contains(*id)).cloned().collect())
}
