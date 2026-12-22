use base64::{engine::general_purpose::STANDARD, Engine};

use super::request::{UploadRunArtifactRequest, ValidatedRunArtifact, MAX_RUN_ARTIFACT_BYTES};
use crate::modules::api::service::ApiError;

/// Longest accepted label, in characters.
const MAX_NAME_CHARS: usize = 200;
/// Evidence kinds an upload may carry.
const KINDS: [&str; 3] = ["screenshot", "build_log", "test_summary"];
/// Allowed content types, each with the extension its stored file gets.
const CONTENT_TYPES: [(&str, &str); 4] = [
    ("image/png", "png"),
    ("image/jpeg", "jpg"),
    ("text/plain", "txt"),
    ("application/json", "json"),
];

/// Checks kind, label, content type and size, then decodes the file.
pub(crate) fn validate_run_artifact(
    request: UploadRunArtifactRequest,
) -> Result<ValidatedRunArtifact, ApiError> {
    if !KINDS.contains(&request.kind.as_str()) {
        return Err(bad("kind must be screenshot, build_log or test_summary"));
    }
    let name = request.name.trim().to_string();
    if name.is_empty()
        || name.chars().count() > MAX_NAME_CHARS
        || name.chars().any(char::is_control)
    {
        return Err(bad("name must be 1 to 200 printable characters"));
    }
    let (content_type, extension) = CONTENT_TYPES
        .iter()
        .copied()
        .find(|(allowed, _)| *allowed == request.content_type)
        .ok_or_else(|| {
            bad("content_type must be image/png, image/jpeg, text/plain or application/json")
        })?;
    if request.data_base64.len() > encoded_len(MAX_RUN_ARTIFACT_BYTES) {
        return Err(too_large());
    }
    let bytes = STANDARD
        .decode(&request.data_base64)
        .map_err(|_error| bad("data_base64 must be standard base64"))?;
    if bytes.is_empty() {
        return Err(bad("the file must not be empty"));
    }
    if bytes.len() > MAX_RUN_ARTIFACT_BYTES {
        return Err(too_large());
    }
    Ok(ValidatedRunArtifact {
        kind: request.kind,
        name,
        content_type,
        extension,
        bytes,
    })
}

/// Padded base64 length of `bytes` raw bytes.
const fn encoded_len(bytes: usize) -> usize {
    bytes.div_ceil(3) * 4
}

/// A bad-request error with `message`.
fn bad(message: &str) -> ApiError {
    ApiError::BadRequest(message.to_string())
}

/// The error for a file over the size cap.
fn too_large() -> ApiError {
    ApiError::PayloadTooLarge(format!(
        "the file must be at most {MAX_RUN_ARTIFACT_BYTES} bytes"
    ))
}

#[cfg(test)]
#[path = "runs.artifact_upload.rules_tests.rs"]
mod rules_tests;
