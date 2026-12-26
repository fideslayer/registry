use axum::http::HeaderMap;
use hmac::{Hmac, KeyInit, Mac};
use sha2::Sha256;

/// Signed Gateway headers for the subject `user-<workspace>` selecting `<workspace>`.
pub(crate) fn gateway_headers(workspace: &str) -> HeaderMap {
    let subject = format!("user-{workspace}");
    let issued_at = crate::modules::api::clock::now_unix().to_string();
    let payload = format!("v1\n{subject}\n{workspace}\n{issued_at}\nnonce");
    let mut mac = Hmac::<Sha256>::new_from_slice(b"gateway-shared-secret").expect("hmac key");
    mac.update(payload.as_bytes());
    let signature = hex::encode(mac.finalize().into_bytes());
    let mut headers = HeaderMap::new();
    for (name, value) in [
        ("x-mcp-api-key", "gateway-api-key"),
        ("x-fideslayer-context-version", "v1"),
        ("x-fideslayer-context-sub", &subject),
        ("x-fideslayer-context-workspace-id", workspace),
        ("x-fideslayer-context-issued-at", &issued_at),
        ("x-fideslayer-context-nonce", "nonce"),
        ("x-fideslayer-context-signature", &signature),
    ] {
        headers.insert(name, value.parse().expect("header value"));
    }
    headers
}
