use std::{collections::BTreeSet, sync::Arc};

use axum::{body::Bytes, extract::{rejection::BytesRejection, State}, http::{header, HeaderMap, StatusCode}, response::{IntoResponse, Response}, Json};
use serde::{Deserialize, Serialize};
use subtle::ConstantTimeEq;

use super::delete_store::delete_workspace_rows;
use super::orphans_auth_service::{missing_in_auth_service, RUN_DEADLINE};
use super::orphans_store::stored_workspace_ids;
use crate::modules::api::service::{ApiError, AppState};

/// The id that Systems get before they belong to a Workspace. It is never an orphan.
const PROTECTED_WORKSPACE_ID: &str = "legacy-unassigned";

/// The most Workspaces one real run may name, so that one call stays short.
const MAX_NAMED_WORKSPACES: usize = 100;

/// How many ids a refusal lists before it says "and N more".
const LISTED_IDS: usize = 20;

/// The largest body this route reads. A real body is a few hundred bytes plus the named ids.
pub(crate) const BODY_LIMIT_BYTES: usize = 64 * 1024;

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
    body: Result<Bytes, BytesRejection>,
) -> Result<Json<CleanupReport>, ApiError> {
    require_service_key(&state, &headers)?;
    let request = read_request(body)?;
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
    if named.len() > MAX_NAMED_WORKSPACES {
        return Err(ApiError::cleanup(
            StatusCode::BAD_REQUEST,
            format!("bad request: name at most {MAX_NAMED_WORKSPACES} Workspaces per call. Nothing was deleted."),
            format!("{} ids named", named.len()),
        ));
    }
    let deadline = std::time::Instant::now() + RUN_DEADLINE;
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
    let orphaned = missing_in_auth_service(&state, &ids, deadline).await?;
    let not_orphans: Vec<&String> = named.iter().filter(|id| !orphaned.contains(id)).collect();
    if !not_orphans.is_empty() {
        let list = shown(&not_orphans);
        return Err(ApiError::cleanup(
            StatusCode::CONFLICT,
            format!("these Workspaces are not orphaned now: [{list}]. Nothing was deleted. An id may have been deleted by an earlier run. Do a new dry run."),
            format!("named ids that are not orphans: {list}"),
        ));
    }
    let mut deleted: Vec<(String, u64)> = Vec::new();
    for id in orphaned.iter().filter(|id| !dry_run && named.contains(*id)) {
        // Ask again just before the delete: a Workspace that came back since the check must stay.
        let came_back = match missing_in_auth_service(&state, std::slice::from_ref(id), deadline).await {
            Ok(missing) => missing.is_empty(),
            Err(error) => return Err(recheck_failed(error, id, &deleted, &named)),
        };
        if came_back {
            let done = join(deleted.iter().map(|(name, _)| name.as_str()));
            let rest = remaining_ids(&named, &deleted, Some(id));
            return Err(ApiError::cleanup(
                StatusCode::CONFLICT,
                format!(
                    "conflict: Workspace {id} exists in Auth Service again, so it was not deleted. \
                     Already deleted: [{done}]. Do a new dry run, or send the other ids that remain: [{rest}]."
                ),
                format!("Workspace {id} came back before its delete"),
            ));
        }
        match state.with_db(|db| delete_workspace_rows(db, id)) {
            Ok(rows) => {
                tracing::info!(workspace_id = %id, rows, "deleted Registry data of a Workspace that Auth Service no longer has");
                deleted.push((id.clone(), rows));
            }
            Err(error) => {
                let remaining = remaining_ids(&named, &deleted, None);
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

/// Answers a method other than POST on this route with a message and a log line. The key is checked
/// first, so that a caller without it learns nothing and cannot fill the log with 405 lines.
pub(crate) async fn refuse_orphans_method(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
) -> Response {
    if let Err(unauthorized) = require_service_key(&state, &headers) {
        return unauthorized.into_response();
    }
    let refusal = ApiError::cleanup(
        StatusCode::METHOD_NOT_ALLOWED,
        "method not allowed: this route takes POST only. Nothing was deleted.",
        "method refused",
    );
    ([(header::ALLOW, "POST")], refusal).into_response()
}

/// Reads the body of a call: no body is a dry run. Every refusal says that nothing was deleted.
fn read_request(body: Result<Bytes, BytesRejection>) -> Result<CleanupRequest, ApiError> {
    let body = body.map_err(|rejection| {
        ApiError::cleanup(
            rejection.status(),
            format!(
                "the body could not be read, or it is larger than {BODY_LIMIT_BYTES} bytes. \
                 Nothing was deleted."
            ),
            format!("body refused: {}", rejection.body_text()),
        )
    })?;
    if body.is_empty() {
        return Ok(CleanupRequest { dry_run: true, workspace_ids: Vec::new() });
    }
    serde_json::from_slice::<CleanupRequest>(&body).map_err(|error| {
        ApiError::cleanup(
            StatusCode::BAD_REQUEST,
            "bad request: the body must be {\"dry_run\": true} or {\"dry_run\": false, \"workspace_ids\": [...]}. \
             Nothing was deleted.",
            format!("body refused: {error}"),
        )
    })
}

/// Lists the first ids of a refusal and counts the rest, so that the message stays short.
fn shown(ids: &[&String]) -> String {
    let first = join(ids.iter().take(LISTED_IDS).map(|id| id.as_str()));
    match ids.len().checked_sub(LISTED_IDS) {
        Some(rest) if rest > 0 => format!("{first}, and {rest} more"),
        _ => first,
    }
}

/// Names why a key was refused, for the log. It never holds the key.
fn key_refusal(configured: bool, headers: &HeaderMap) -> &'static str {
    if !configured {
        "service key is not configured on the server"
    } else if !headers.contains_key("x-mcp-api-key") {
        "service key header missing"
    } else if headers.get("x-mcp-api-key").and_then(|value| value.to_str().ok()).is_none() {
        "service key header is not valid text"
    } else {
        "service key refused"
    }
}

/// The named ids that are not deleted yet, for the ids to send again. `skip` leaves one out.
fn remaining_ids(named: &BTreeSet<String>, deleted: &[(String, u64)], skip: Option<&str>) -> String {
    join(
        named
            .iter()
            .filter(|name| Some(name.as_str()) != skip && !deleted.iter().any(|(done, _)| done == *name))
            .map(String::as_str),
    )
}

/// Rewords a failed re-check inside the delete loop: earlier Workspaces may already be deleted, so
/// the message must not say that nothing was.
fn recheck_failed(error: ApiError, id: &str, deleted: &[(String, u64)], named: &BTreeSet<String>) -> ApiError {
    let Some((status, cause)) = error.cleanup_status_and_cause() else {
        return error;
    };
    let done = join(deleted.iter().map(|(name, _)| name.as_str()));
    let remaining = remaining_ids(named, deleted, None);
    ApiError::cleanup(
        status,
        format!(
            "cleanup stopped: Auth Service could not confirm Workspace {id} just before its delete, so it was not deleted. \
             Already deleted: [{done}]. A retry is safe: send the ids that remain: [{remaining}]."
        ),
        cause,
    )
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
        "cleanup stopped: deleting Workspace {failed} failed; it was rolled back, or if the connection broke its state is unknown (a dry run shows it). \
         Already deleted: [{done}]. A retry is safe: send the ids that remain: [{remaining}]."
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
            key_refusal(expected.is_some(), headers),
        )),
    }
}
