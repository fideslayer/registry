use axum::http::StatusCode;
use hmac::{Hmac, KeyInit, Mac};
use sha2::Sha256;

/// HMAC-SHA256 that GitHub uses for the webhook signature.
type HmacSha256 = Hmac<Sha256>;

/// HMAC over the body with the secret. HMAC takes a key of any length, so the key cannot fail.
fn keyed_mac(secret: &str) -> HmacSha256 {
    HmacSha256::new_from_slice(secret.as_bytes()).expect("HMAC accepts any key length")
}

/// Checks `X-Hub-Signature-256` over the raw body. No secret gives 404; a bad signature gives 401.
pub(crate) fn check_signature(
    secret: Option<&str>,
    signature: Option<&str>,
    body: &[u8],
) -> Result<(), StatusCode> {
    let secret = secret
        .filter(|value| !value.is_empty())
        .ok_or(StatusCode::NOT_FOUND)?;
    let digest = signature
        .and_then(|value| value.strip_prefix("sha256="))
        .and_then(|hex_digest| hex::decode(hex_digest).ok())
        .ok_or(StatusCode::UNAUTHORIZED)?;
    let mut mac = keyed_mac(secret);
    mac.update(body);
    // verify_slice compares in constant time.
    mac.verify_slice(&digest)
        .map_err(|_error| StatusCode::UNAUTHORIZED)
}

#[cfg(test)]
#[path = "routes.github_app_webhook_signature_tests.rs"]
mod tests;
