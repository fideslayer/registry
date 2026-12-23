//! Request and record types of the "not applicable" decision.
use serde::{Deserialize, Serialize};

use super::head_sha::valid_head_sha;
use crate::modules::api::service::ApiError;

/// Longest reason that a record keeps, in characters.
const MAX_REASON_CHARS: usize = 500;

#[derive(Debug, Deserialize, utoipa::ToSchema)]
/// Body of a not-applicable record.
pub(crate) struct NotApplicableRequest {
    /// GitHub numeric repository identifier. Required when the System links more than one repository.
    pub(crate) repository_id: Option<String>,
    /// Pull request number in that repository.
    pub(crate) pr_number: u64,
    /// Pull request head commit: 40 lowercase hexadecimal characters.
    pub(crate) head_sha: String,
    /// Why no `FidesLayer` flow fits this pull request. Required; shown on the GitHub check.
    pub(crate) reason: String,
}

#[derive(Debug, Serialize, utoipa::ToSchema)]
/// A recorded "not applicable" decision for one pull request head commit.
pub(crate) struct NotApplicableRecord {
    /// GitHub full repository name that the System links.
    pub(crate) repository: String,
    /// Pull request number.
    pub(crate) pr_number: u64,
    /// Pull request head commit that the record covers.
    pub(crate) head_sha: String,
    /// Why no flow fits.
    pub(crate) reason: String,
    /// Registry user who recorded it.
    pub(crate) recorded_by: String,
    /// When it was recorded, RFC 3339.
    pub(crate) recorded_at: String,
    /// True when GitHub's `validation` check was set to green for this commit.
    pub(crate) check_updated: bool,
}

/// Checks the request fields and returns the trimmed reason.
pub(super) fn checked_request(request: &NotApplicableRequest) -> Result<String, ApiError> {
    let reason = request.reason.trim().to_string();
    if let Some(repository_id) = request.repository_id.as_deref() {
        if repository_id.is_empty() || !repository_id.bytes().all(|byte| byte.is_ascii_digit()) {
            let message = "repository_id must be a numeric GitHub repository id";
            return Err(ApiError::BadRequest(message.to_string()));
        }
    }
    if reason.is_empty() || reason.chars().count() > MAX_REASON_CHARS {
        let message = format!("reason must be 1 to {MAX_REASON_CHARS} characters");
        return Err(ApiError::BadRequest(message));
    }
    if request.pr_number == 0 {
        return Err(ApiError::BadRequest("pr_number must be positive".to_string()));
    }
    if !valid_head_sha(&request.head_sha) {
        let message = "head_sha must be 40 lowercase hexadecimal characters";
        return Err(ApiError::BadRequest(message.to_string()));
    }
    Ok(reason)
}
