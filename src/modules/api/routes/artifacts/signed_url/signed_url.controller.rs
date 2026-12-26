use std::{collections::HashSet, path::PathBuf, sync::Arc};

use axum::{
    extract::{Path, Query, State},
    http::HeaderMap,
    response::Response,
    Json,
};
use percent_encoding::{utf8_percent_encode, NON_ALPHANUMERIC};
use serde::{Deserialize, Serialize};

use crate::modules::api::service::{
    load_flows, load_runs, require_workspace_membership, run_belongs_to_viewable_system,
    runs_lifecycle_service::artifact_upload_controller::lookup::uploaded_artifact_file,
    systems_repository::load_systems_for_workspace, ApiError, AppState, StoredRun,
};

use super::path_validation::safe_relative_artifact_path;
use super::read::{artifact_response, stored_upload};
use super::record_lookup::recorded_artifact_file;
use super::signed_url_token::{now_secs, sign, signing_key, verify, SIGNED_URL_TTL_SECS, SIGNING_KEY_ENV};

/// A signed link to one artifact, valid until `expires_at`.
#[derive(Serialize, utoipa::ToSchema)]
pub(crate) struct SignedArtifactUrl {
    /// Path and query of the link, relative to the registry origin.
    url: String,
    /// Unix time in seconds after which the link returns 403.
    expires_at: u64,
}

/// Signature query parameters. Missing values become empty and fail verification with 403.
#[derive(Deserialize)]
pub(crate) struct SignatureQuery {
    /// Expiry in Unix seconds, as signed.
    #[serde(default)]
    exp: String,
    /// Hex HMAC-SHA256 over the workspace, artifact and expiry.
    #[serde(default)]
    sig: String,
}

/// Issues a short-lived link to one artifact recorded in a workspace the caller can view.
#[utoipa::path(
    post,
    path = "/api/v1/workspaces/{workspace_id}/artifacts/{artifact}/signed-url",
    params(
        ("workspace_id" = String, Path, description = "Workspace identifier"),
        ("artifact" = String, Path, description = "Percent-encoded recorded artifact path")
    ),
    responses(
        (status = 200, description = "Signed link valid for five minutes", body = SignedArtifactUrl),
        (status = 403, description = "Not allowed, or the artifact is not recorded in this workspace")
    )
)]
pub(crate) async fn create_signed_url(
    State(state): State<Arc<AppState>>,
    Path((workspace_id, artifact)): Path<(String, String)>,
    headers: HeaderMap,
) -> Result<Json<SignedArtifactUrl>, ApiError> {
    require_workspace_membership(&state, &headers, &workspace_id).await?;
    safe_relative_artifact_path(&artifact)?;
    workspace_artifact_file(&state, &workspace_id, &artifact)?;
    let key = signing_key()
        .ok_or_else(|| {
            ApiError::Configuration(format!(
                "{SIGNING_KEY_ENV} is unset or shorter than 32 bytes"
            ))
        })?;
    let expires_at = now_secs().saturating_add(SIGNED_URL_TTL_SECS);
    let signature = sign(&key, &workspace_id, &artifact, expires_at);
    let workspace = utf8_percent_encode(&workspace_id, NON_ALPHANUMERIC);
    let encoded = utf8_percent_encode(&artifact, NON_ALPHANUMERIC);
    Ok(Json(SignedArtifactUrl {
        url: format!(
            "/api/v1/workspaces/{workspace}/artifacts/{encoded}?exp={expires_at}&sig={signature}"
        ),
        expires_at,
    }))
}

/// Serves one artifact to a holder of a valid signed link. The link is the credential.
#[utoipa::path(
    get,
    path = "/api/v1/workspaces/{workspace_id}/artifacts/{artifact}",
    params(
        ("workspace_id" = String, Path, description = "Workspace identifier"),
        ("artifact" = String, Path, description = "Percent-encoded recorded artifact path"),
        ("exp" = String, Query, description = "Expiry in Unix seconds"),
        ("sig" = String, Query, description = "Hex HMAC-SHA256 signature")
    ),
    responses(
        (status = 200, description = "Artifact bytes"),
        (status = 400, description = "The artifact path leaves the artifacts directory"),
        (status = 403, description = "Bad, expired or foreign signature")
    )
)]
pub(crate) async fn signed_artifact(
    State(state): State<Arc<AppState>>,
    Path((workspace_id, artifact)): Path<(String, String)>,
    Query(query): Query<SignatureQuery>,
) -> Result<Response, ApiError> {
    let Ok(expires_at) = query.exp.parse::<u64>() else {
        return Err(ApiError::SignedLinkRefused);
    };
    let key = signing_key().ok_or(ApiError::Forbidden)?;
    if !verify(&key, &workspace_id, &artifact, expires_at, &query.sig, now_secs()) {
        return Err(ApiError::SignedLinkRefused);
    }
    safe_relative_artifact_path(&artifact)?;
    let file = workspace_artifact_file(&state, &workspace_id, &artifact)?;
    if let Some(response) = stored_upload(&state, &artifact)? {
        return Ok(response);
    }
    artifact_response(&file).await
}

/// Resolves an artifact recorded by a run of a system in `workspace_id`.
///
/// Artifacts of other workspaces, and unrecorded paths, return 403 so that a caller cannot probe them.
pub(crate) fn workspace_artifact_file(
    state: &AppState,
    workspace_id: &str,
    artifact: &str,
) -> Result<PathBuf, ApiError> {
    let system_ids: HashSet<String> = load_systems_for_workspace(state, workspace_id)?
        .into_iter()
        .map(|system| system.id)
        .collect();
    let (runs, flows) = state.with_db(|db| Ok((load_runs(db)?, load_flows(db)?)))?;
    let in_workspace: Vec<&StoredRun> = runs
        .iter()
        .filter(|stored| {
            run_belongs_to_viewable_system(&stored.run, &flows)
                .is_some_and(|system_id| system_ids.contains(&system_id))
        })
        .collect();
    if let Some(file) = recorded_artifact_file(in_workspace.iter().copied(), artifact) {
        return Ok(file);
    }
    let run_ids: Vec<String> = in_workspace.iter().map(|stored| stored.run.id.clone()).collect();
    state
        .with_db(|db| uploaded_artifact_file(db, &state.settings.artifacts_dir, &run_ids, artifact))?
        .ok_or(ApiError::Forbidden)
}
