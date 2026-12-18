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

fn now() -> i64 {
    crate::modules::api::clock::now_unix()
}
