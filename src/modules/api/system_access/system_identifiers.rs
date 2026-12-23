use super::super::{ApiError, Flow};

/// Requires a non-blank system identifier from a flow.
pub(crate) fn required_flow_system_id(flow: &Flow) -> Result<&str, ApiError> {
    flow.system_id
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .ok_or_else(|| ApiError::BadRequest("flow.system_id is required".to_string()))
}

/// Parses a required UUID system identifier into its canonical form.
pub(crate) fn normalized_system_id(value: &str) -> Result<String, ApiError> {
    let trimmed = value.trim();
    if trimmed.is_empty() {
        return Err(ApiError::BadRequest("system_id is required".to_string()));
    }
    parsed_system_id(trimmed).map(|system_id| system_id.to_string())
}

/// Parses a System identifier into a UUID. Every System route answers a malformed id with this one message.
pub(crate) fn parsed_system_id(value: &str) -> Result<uuid::Uuid, ApiError> {
    uuid::Uuid::parse_str(value)
        .map_err(|_error| ApiError::BadRequest("system_id must be a UUID".to_string()))
}
