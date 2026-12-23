use std::sync::Arc;

use axum::{body::Bytes, extract::State, http::HeaderMap, Json};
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
}

/// Lists, or deletes, the Registry data of Workspaces that Auth Service no longer has.
///
/// Only the service key (`x-mcp-api-key`) may call it; no user token can. A call with no body or
/// `{"dry_run": true}` deletes nothing. Send `{"dry_run": false}` to delete. Every id is checked
/// with Auth Service first; if that fails or leaves an id unanswered, nothing is deleted.
/// This route is not in the `OpenAPI` contract: it is an operator tool, not a product API.
pub(crate) async fn clean_orphaned_workspaces(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    body: Bytes,
) -> Result<Json<CleanupReport>, ApiError> {
    require_service_key(&state, &headers)?;
    let dry_run = if body.is_empty() { true } else { serde_json::from_slice::<CleanupRequest>(&body)?.dry_run };
    let ids: Vec<String> = state
        .with_db(stored_workspace_ids)?
        .into_iter()
        .filter(|id| id != PROTECTED_WORKSPACE_ID)
        .collect();
    let orphaned = missing_in_auth_service(&state, &ids).await?;
    let mut deleted: Vec<(String, u64)> = Vec::new();
    for id in orphaned.iter().filter(|_| !dry_run).filter(|id| *id != PROTECTED_WORKSPACE_ID) {
        match state.with_db(|db| delete_workspace_rows(db, id)) {
            Ok(rows) => {
                tracing::info!(workspace_id = %id, rows, "deleted Registry data of a Workspace that Auth Service no longer has");
                deleted.push((id.clone(), rows));
            }
            Err(error) => {
                tracing::error!(workspace_id = %id, %error, "cleanup stopped: a Workspace delete failed");
                return Err(ApiError::CleanupStopped(stopped_message(&deleted, id)));
            }
        }
    }
    tracing::info!(dry_run, checked = ids.len(), orphaned = orphaned.len(), deleted = deleted.len(), "orphaned Workspace cleanup finished");
    Ok(Json(CleanupReport { dry_run, checked: ids.len(), orphaned, deleted }))
}

/// Says what a stopped cleanup did: each Workspace is deleted in its own transaction, so the failed
/// one is unchanged and a new run continues with it.
fn stopped_message(deleted: &[(String, u64)], failed: &str) -> String {
    let done: Vec<&str> = deleted.iter().map(|(id, _)| id.as_str()).collect();
    format!(
        "deleting Workspace {failed} failed, and it is unchanged. Already deleted: [{}]. \
         Run the cleanup again: a retry is safe and continues with the rest.",
        done.join(", ")
    )
}

/// Refuses the call unless it carries the configured service key.
fn require_service_key(state: &AppState, headers: &HeaderMap) -> Result<(), ApiError> {
    let expected = state.settings.mcp_api_key.as_deref().filter(|key| !key.is_empty());
    let provided = headers.get("x-mcp-api-key").and_then(|value| value.to_str().ok());
    match (expected, provided) {
        (Some(expected), Some(provided)) if bool::from(provided.as_bytes().ct_eq(expected.as_bytes())) => Ok(()),
        _ => Err(ApiError::ServiceKeyRequired),
    }
}
