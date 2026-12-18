use std::sync::Arc;

use axum::{
    extract::{Path, Query, State},
    http::HeaderMap,
    response::Response,
    Json,
};
use percent_encoding::{utf8_percent_encode, NON_ALPHANUMERIC};
use serde::{Deserialize, Serialize};

use crate::modules::api::service::{require_workspace_membership, ApiError, AppState};
use super::path_validation::safe_relative_artifact_path;
use super::read::read_artifact;
use super::signed_url_token::{now_secs, sign, signing_key, verify, SIGNED_URL_TTL_SECS, SIGNING_KEY_ENV};

/// A signed link to one artifact, valid until `expires_at`.
#[derive(Serialize)]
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

/// Issues a short-lived link to one artifact for a caller that can view the workspace.
pub(crate) async fn create_signed_url(
    State(state): State<Arc<AppState>>,
    Path((workspace_id, artifact)): Path<(String, String)>,
    headers: HeaderMap,
) -> Result<Json<SignedArtifactUrl>, ApiError> {
    require_workspace_membership(&state, &headers, &workspace_id).await?;
    safe_relative_artifact_path(&artifact)?;
    let key = signing_key()
        .ok_or_else(|| ApiError::Configuration(format!("{SIGNING_KEY_ENV} is not set")))?;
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
pub(crate) async fn signed_artifact(
    State(state): State<Arc<AppState>>,
    Path((workspace_id, artifact)): Path<(String, String)>,
    Query(query): Query<SignatureQuery>,
) -> Result<Response, ApiError> {
    let Ok(expires_at) = query.exp.parse::<u64>() else {
        return Err(ApiError::Forbidden);
    };
    let key = signing_key().ok_or(ApiError::Forbidden)?;
    if !verify(&key, &workspace_id, &artifact, expires_at, &query.sig, now_secs()) {
        return Err(ApiError::Forbidden);
    }
    read_artifact(&state, &artifact).await
}
