type HmacSha256 = Hmac<Sha256>;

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
