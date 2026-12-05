type HmacSha256 = Hmac<Sha256>;

const GATEWAY_SECRET: &str = "gateway-shared-secret";
const SERVICE_KEY: &str = "registry-secret";

/// Builds the v2 `x-fideslayer-context-*` headers for a browser session, the default
/// context the Gateway signs and forwards (mcp-gateway `send_owning_service_request.rs`).
fn signed_gateway_headers(
    secret: &str,
    subject: &str,
    workspace_id: &str,
    issued_at: i64,
    nonce: &str,
) -> HeaderMap {
    signed_gateway_v2_headers(
        secret,
        subject,
        workspace_id,
        issued_at,
        nonce,
        ("ui", "session", "-"),
    )
}

/// Builds signed v2 headers with explicit channel, credential type and client.
fn signed_gateway_v2_headers(
    secret: &str,
    subject: &str,
    workspace_id: &str,
    issued_at: i64,
    nonce: &str,
    (channel, credential_type, client): (&str, &str, &str),
) -> HeaderMap {
    signed_context(
        secret,
        "v2",
        subject,
        workspace_id,
        issued_at,
        nonce,
        &[
            ("x-fideslayer-context-channel", channel),
            ("x-fideslayer-context-credential-type", credential_type),
            ("x-fideslayer-context-client", client),
        ],
    )
}

/// Builds the legacy v1 headers, which the registry still accepts as unknown facts.
fn signed_gateway_v1_headers(
    secret: &str,
    subject: &str,
    workspace_id: &str,
    issued_at: i64,
    nonce: &str,
) -> HeaderMap {
    signed_context(secret, "v1", subject, workspace_id, issued_at, nonce, &[])
}

/// Signs the newline-joined payload, then sets the version, subject, facts and signature.
fn signed_context(
    secret: &str,
    version: &str,
    subject: &str,
    workspace_id: &str,
    issued_at: i64,
    nonce: &str,
    facts: &[(&'static str, &str)],
) -> HeaderMap {
    let issued_at = issued_at.to_string();
    let mut payload_fields = vec![version, subject, workspace_id, issued_at.as_str(), nonce];
    payload_fields.extend(facts.iter().map(|(_, value)| *value));
    let mut mac = HmacSha256::new_from_slice(secret.as_bytes()).expect("hmac key");
    mac.update(payload_fields.join("\n").as_bytes());
    let signature = hex::encode(mac.finalize().into_bytes());
    let mut headers = HeaderMap::new();
    headers.insert("x-mcp-api-key", "gateway-api-key".parse().expect("api key"));
    let mut context = vec![
        ("x-fideslayer-context-version", version),
        ("x-fideslayer-context-sub", subject),
        ("x-fideslayer-context-workspace-id", workspace_id),
        ("x-fideslayer-context-issued-at", issued_at.as_str()),
        ("x-fideslayer-context-nonce", nonce),
    ];
    context.extend_from_slice(facts);
    for (name, value) in context {
        headers.insert(name, value.parse().expect("header value"));
    }
    headers.insert(
        "x-fideslayer-context-signature",
        signature.parse().expect("signature"),
    );
    headers
}

fn now() -> i64 {
    crate::modules::api::clock::now_unix()
}
