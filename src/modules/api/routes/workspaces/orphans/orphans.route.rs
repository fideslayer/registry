use std::{collections::BTreeSet, sync::Arc};

use axum::{body::Bytes, extract::State, http::{HeaderMap, StatusCode}, Json};
use serde::{Deserialize, Serialize};
use subtle::ConstantTimeEq;

use super::delete_store::delete_workspace_rows;
use super::orphans_auth_service::missing_in_auth_service;
use super::orphans_store::stored_workspace_ids;
use crate::modules::api::service::{ApiError, AppState};

/// The id that Systems get before they belong to a Workspace. It is never an orphan.
const PROTECTED_WORKSPACE_ID: &str = "legacy-unassigned";

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
/// Body of the cleanup call. An empty body is a dry run.
struct CleanupRequest {
    /// `false` deletes; anything else, or no body, only reports.
    dry_run: bool,
    /// For a real run: the Workspaces to delete, taken from a dry run.
    #[serde(default)]
    workspace_ids: Vec<String>,
}

#[derive(Serialize)]
/// What the cleanup found and did.
pub(crate) struct CleanupReport {
    /// Whether this call only reported.
    dry_run: bool,
    /// How many Workspace ids the Registry tables hold, without the protected one.
    checked: usize,
    /// The Workspace ids that Auth Service says no longer exist.
    orphaned: Vec<String>,
    /// The Workspace ids whose rows were deleted by this call, with the row count of each.
    deleted: Vec<(String, u64)>,
    /// Orphans that this call did not delete because it did not name them.
    untouched: Vec<String>,
}

/// Lists, or deletes, the Registry data of Workspaces that Auth Service no longer has.
///
/// Only the service key (`x-mcp-api-key`) may call it; no user token can. A call with no body or
/// `{"dry_run": true}` deletes nothing and lists the orphans. A real run is
/// `{"dry_run": false, "workspace_ids": [...]}` with ids taken from a dry run: it deletes only the
/// named Workspaces, and only when every one is an orphan at that moment, so a wrong answer from Auth
/// Service cannot delete more than the operator named. If Auth Service fails or leaves an id
/// unanswered, nothing is deleted. This route is not in the `OpenAPI` contract: it is an operator tool.
pub(crate) async fn clean_orphaned_workspaces(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    body: Bytes,
) -> Result<Json<CleanupReport>, ApiError> {
    require_service_key(&state, &headers)?;
    let request = if body.is_empty() {
        CleanupRequest { dry_run: true, workspace_ids: Vec::new() }
    } else {
        serde_json::from_slice::<CleanupRequest>(&body).map_err(|error| {
            ApiError::cleanup(
                StatusCode::BAD_REQUEST,
                "bad request: the body must be {\"dry_run\": true} or {\"dry_run\": false, \"workspace_ids\": [...]}. \
                 Nothing was deleted.",
                format!("body refused: {error}"),
            )
        })?
    };
    let dry_run = request.dry_run;
    let named: BTreeSet<String> = request.workspace_ids.into_iter().collect();
    if !dry_run && named.is_empty() {
        return Err(ApiError::cleanup(
            StatusCode::BAD_REQUEST,
            "bad request: a real run must name the Workspaces to delete. Do a dry run first, then send \
             {\"dry_run\": false, \"workspace_ids\": [the ids from the dry run]}. Nothing was deleted.",
            "real run without workspace_ids",
        ));
    }
    let stored = state.with_db(stored_workspace_ids).map_err(|error| {
        ApiError::cleanup(
            StatusCode::INTERNAL_SERVER_ERROR,
            "could not read the Registry tables. Nothing was deleted. Try again.",
            format!("reading Workspace ids failed: {error}"),
        )
    })?;
    let ids: Vec<String> = stored
        .into_iter()
        .filter(|id| id != PROTECTED_WORKSPACE_ID)
        .collect();
    let orphaned = missing_in_auth_service(&state, &ids).await?;
    let not_orphans: Vec<&String> = named.iter().filter(|id| !orphaned.contains(id)).collect();
    if !not_orphans.is_empty() {
        let list = join(not_orphans.iter().map(|id| id.as_str()));
        return Err(ApiError::cleanup(
            StatusCode::CONFLICT,
            format!("these Workspaces are not orphaned now: [{list}]. Nothing was deleted. An id may have been deleted by an earlier run. Do a new dry run."),
            format!("named ids that are not orphans: {list}"),
        ));
    }
    let mut deleted: Vec<(String, u64)> = Vec::new();
    for id in orphaned.iter().filter(|id| !dry_run && named.contains(*id)) {
        match state.with_db(|db| delete_workspace_rows(db, id)) {
            Ok(rows) => {
                tracing::info!(workspace_id = %id, rows, "deleted Registry data of a Workspace that Auth Service no longer has");
                deleted.push((id.clone(), rows));
            }
            Err(error) => {
                let remaining = join(named.iter().filter(|name| !deleted.iter().any(|(done, _)| done == *name)).map(String::as_str));
                return Err(ApiError::cleanup(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    stopped_message(&deleted, id, &remaining),
                    format!("delete of Workspace {id} failed: {error}"),
                ));
            }
        }
    }
    let untouched: Vec<String> = orphaned.iter().filter(|id| !dry_run && !named.contains(*id)).cloned().collect();
    tracing::info!(dry_run, checked = ids.len(), orphaned = orphaned.len(), deleted = deleted.len(), untouched = untouched.len(), "orphaned Workspace cleanup finished");
    Ok(Json(CleanupReport { dry_run, checked: ids.len(), orphaned, deleted, untouched }))
}

/// Joins ids for a message.
fn join<'id>(ids: impl Iterator<Item = &'id str>) -> String {
    ids.collect::<Vec<_>>().join(", ")
}

/// Says what a stopped cleanup did: each Workspace is deleted in its own transaction, so the failed
/// one is unchanged. `remaining` holds the ids to send again.
fn stopped_message(deleted: &[(String, u64)], failed: &str, remaining: &str) -> String {
    let done = join(deleted.iter().map(|(id, _)| id.as_str()));
    format!(
        "cleanup stopped: deleting Workspace {failed} failed, and it is unchanged. Already deleted: [{done}]. \
         A retry is safe: send the ids that remain: [{remaining}]."
    )
}

/// Refuses the call unless it carries the configured service key. The key itself is never logged.
fn require_service_key(state: &AppState, headers: &HeaderMap) -> Result<(), ApiError> {
    let expected = state.settings.mcp_api_key.as_deref().filter(|key| !key.is_empty());
    let provided = headers.get("x-mcp-api-key").and_then(|value| value.to_str().ok());
    match (expected, provided) {
        (Some(expected), Some(provided)) if bool::from(provided.as_bytes().ct_eq(expected.as_bytes())) => Ok(()),
        _ => Err(ApiError::cleanup(
            StatusCode::UNAUTHORIZED,
            "unauthorized: a valid service key is needed in the x-mcp-api-key header.",
            if provided.is_some() { "service key refused" } else { "service key header missing" },
        )),
    }
}
