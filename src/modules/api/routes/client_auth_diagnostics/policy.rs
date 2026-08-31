use axum::http::{header, HeaderMap};

use crate::modules::api::service::ApiError;

/// Rejects credential-bearing headers so this pre-auth endpoint cannot receive a bearer token.
pub(super) fn reject_credentials(headers: &HeaderMap) -> Result<(), ApiError> {
    if headers.contains_key(header::AUTHORIZATION) || headers.contains_key(header::COOKIE) {
        return Err(ApiError::BadRequest("client-auth diagnostics must not include credentials".to_string()));
    }
    Ok(())
}

/// Validates an Auth0 host without accepting a URL, query string, port, or user-info segment.
pub(super) fn valid_auth0_domain(domain: &str) -> bool {
    if domain.is_empty()
        || domain.len() > 253
        || domain.contains(['/', '?', '#', '@', ':'])
        || domain.split('.').any(|label| {
            label.is_empty()
                || label.len() > 63
                || label.starts_with('-')
                || label.ends_with('-')
                || !label.bytes().all(|byte| byte.is_ascii_alphanumeric() || byte == b'-')
        })
    {
        return false;
    }
    domain != "localhost" && domain.contains('.')
}
