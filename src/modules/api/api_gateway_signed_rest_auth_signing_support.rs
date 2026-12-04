type HmacSha256 = Hmac<Sha256>;

const GATEWAY_SECRET: &str = "gateway-shared-secret";
const SERVICE_KEY: &str = "registry-secret";

/// Builds the same `x-fideslayer-context-*` headers the Gateway signs and forwards
/// instead of a bearer token (mcp-gateway `send_owning_service_request.rs`).
fn signed_gateway_headers(
    secret: &str,
    subject: &str,
    workspace_id: &str,
    issued_at: i64,
    nonce: &str,
) -> HeaderMap {
    let payload = format!("v1\n{subject}\n{workspace_id}\n{issued_at}\n{nonce}");
    let mut mac = HmacSha256::new_from_slice(secret.as_bytes()).expect("hmac key");
    mac.update(payload.as_bytes());
    let signature = hex::encode(mac.finalize().into_bytes());
    let mut headers = HeaderMap::new();
    headers.insert("x-mcp-api-key", "gateway-api-key".parse().expect("api key"));
    for (name, value) in [
        ("x-fideslayer-context-version", "v1".to_string()),
        ("x-fideslayer-context-sub", subject.to_string()),
        (
            "x-fideslayer-context-workspace-id",
            workspace_id.to_string(),
        ),
        ("x-fideslayer-context-issued-at", issued_at.to_string()),
        ("x-fideslayer-context-nonce", nonce.to_string()),
        ("x-fideslayer-context-signature", signature),
    ] {
        headers.insert(name, value.parse().expect("header value"));
    }
    headers
}

fn now() -> i64 {
    crate::modules::api::clock::now_unix()
}
