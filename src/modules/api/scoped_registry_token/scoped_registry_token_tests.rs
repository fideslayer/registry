use std::collections::BTreeMap;
use std::time::{Duration, Instant};

use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use base64::Engine;
use jsonwebtoken::{encode, Algorithm, EncodingKey, Header};
use ring::rand::SystemRandom;
use ring::signature::{Ed25519KeyPair, KeyPair};
use serde_json::{json, Value};

use super::{
    cached_key, cached_key_at, key_for_kid, lock_cache, may_attempt, may_attempt_at,
    parse_ed25519_keys, principal_from_claims, process_state_guard, public_key_for_kid,
    record_attempt, subject_in_workspace, token_workspace, verify_claims, verify_token, ApiError,
    ScopedClaims, ScopedTokenConfig, TokenWorkspace, KEY_TTL, MIN_REFRESH_INTERVAL,
};
use crate::modules::api::action_origin::WriteOrigin;
use crate::modules::api::clock::now_unix;

const ISSUER: &str = "https://auth.example.test";
const AUDIENCE: &str = "https://registry.example.test";
const WORKSPACE: &str = "ws-1";
const KID: &str = "registry-token-1";

/// An Ed25519 key pair for signing test tokens.
struct TestKey {
    /// PKCS#8 private key used to sign.
    pkcs8: Vec<u8>,
    /// Base64url public key as the JWKS lists it.
    public_x: String,
}

/// Creates a fresh Ed25519 key pair.
fn test_key() -> TestKey {
    let pkcs8 = Ed25519KeyPair::generate_pkcs8(&SystemRandom::new())
        .expect("generate key")
        .as_ref()
        .to_vec();
    let pair = Ed25519KeyPair::from_pkcs8(&pkcs8).expect("parse key");
    TestKey {
        public_x: URL_SAFE_NO_PAD.encode(pair.public_key().as_ref()),
        pkcs8,
    }
}

/// Builds the claims of a token that expires `expires_in` seconds from now.
fn claims(expires_in: i64, audience: &str, issuer: &str, workspace: &str) -> Value {
    let now = now_unix();
    json!({
        "iss": issuer,
        "aud": audience,
        "sub": "user-1",
        "workspace_id": workspace,
        "iat": now,
        "exp": now + expires_in,
    })
}

/// Signs `claims` with `key`, naming `kid` in the header.
fn sign(key: &TestKey, kid: &str, claims: &Value) -> String {
    let mut header = Header::new(Algorithm::EdDSA);
    header.kid = Some(kid.to_string());
    encode(&header, claims, &EncodingKey::from_ed_der(&key.pkcs8)).expect("sign token")
}

/// Returns the config that the test tokens target.
fn config() -> ScopedTokenConfig {
    ScopedTokenConfig {
        issuer: ISSUER.to_string(),
        jwks_url: "http://127.0.0.1:1/unused".to_string(),
        audience: AUDIENCE.to_string(),
    }
}

/// Reports whether verification rejected the token with 401.
fn rejected(result: &Result<super::ScopedClaims, ApiError>) -> bool {
    matches!(result, Err(ApiError::Unauthorized))
}

/// Puts `key` in the JWKS cache under `KID`, as a successful fetch would.
fn cache_key(key: &TestKey) {
    let keys = BTreeMap::from([(KID.to_string(), key.public_x.clone())]);
    record_attempt(Some(keys));
}

#[test]
fn valid_token_returns_claims() {
    let key = test_key();
    let token = sign(&key, KID, &claims(600, AUDIENCE, ISSUER, WORKSPACE));
    let result = verify_claims(&token, &key.public_x, &config());
    let claims = result.expect("valid token");
    assert_eq!(claims.sub, "user-1");
    assert_eq!(claims.workspace_id, WORKSPACE);
}

#[test]
fn wrong_audience_is_rejected() {
    let key = test_key();
    let token = sign(&key, KID, &claims(600, "https://other.test", ISSUER, WORKSPACE));
    assert!(rejected(&verify_claims(&token, &key.public_x, &config())));
}

#[test]
fn wrong_issuer_is_rejected() {
    let key = test_key();
    let token = sign(&key, KID, &claims(600, AUDIENCE, "https://evil.test", WORKSPACE));
    assert!(rejected(&verify_claims(&token, &key.public_x, &config())));
}

#[test]
fn expired_token_is_rejected() {
    let key = test_key();
    let token = sign(&key, KID, &claims(-120, AUDIENCE, ISSUER, WORKSPACE));
    assert!(rejected(&verify_claims(&token, &key.public_x, &config())));
}

#[test]
fn token_expired_within_the_leeway_is_accepted() {
    let key = test_key();
    let token = sign(&key, KID, &claims(-10, AUDIENCE, ISSUER, WORKSPACE));
    assert!(verify_claims(&token, &key.public_x, &config()).is_ok());
}

#[test]
fn bad_signature_is_rejected() {
    let signer = test_key();
    let other = test_key();
    let token = sign(&signer, KID, &claims(600, AUDIENCE, ISSUER, WORKSPACE));
    assert!(rejected(&verify_claims(&token, &other.public_x, &config())));
}

#[test]
fn unknown_kid_has_no_key() {
    let key = test_key();
    let keys = std::iter::once((KID.to_string(), key.public_x)).collect();
    assert!(key_for_kid(&keys, "registry-token-2").is_none());
    assert!(key_for_kid(&keys, KID).is_some());
}

#[tokio::test]
async fn non_eddsa_bearer_keeps_the_auth_service_path() {
    let token = jsonwebtoken::encode(
        &Header::new(Algorithm::HS256),
        &json!({ "sub": "user-1" }),
        &EncodingKey::from_secret(b"secret").expect("hmac key"),
    )
    .expect("sign HS256");
    let client = reqwest::Client::new();
    let result = verify_token(&token, &config(), &client).await;
    assert!(matches!(result, Ok(None)));
    let opaque = verify_token("opaque-token", &config(), &client).await;
    assert!(matches!(opaque, Ok(None)));
}

fn token_claims(workspace_id: &str) -> ScopedClaims {
    ScopedClaims {
        sub: "user-1".to_string(),
        workspace_id: workspace_id.to_string(),
    }
}

#[test]
fn subject_must_match_the_token_workspace() {
    let subject = subject_in_workspace(token_claims(WORKSPACE), WORKSPACE);
    assert_eq!(subject.expect("token workspace").as_str(), "user-1");
    let other = subject_in_workspace(token_claims(WORKSPACE), "ws-2");
    assert!(matches!(other, Err(ApiError::Unauthorized)));
}

#[test]
fn token_workspace_tells_own_and_other_workspaces_apart() {
    let own = token_workspace(token_claims(WORKSPACE), WORKSPACE);
    assert!(matches!(&own, TokenWorkspace::InWorkspace(subject) if subject == "user-1"));
    let other = token_workspace(token_claims(WORKSPACE), "ws-2");
    assert!(matches!(other, TokenWorkspace::OtherWorkspace));
}

#[test]
fn principal_keeps_only_the_token_workspace_role() {
    let roles = BTreeMap::from([
        (WORKSPACE.to_string(), "owner".to_string()),
        ("ws-2".to_string(), "owner".to_string()),
    ]);
    let principal = principal_from_claims(token_claims(WORKSPACE), roles).expect("principal");
    assert_eq!(principal.user_id, "user-1");
    assert_eq!(principal.workspace_ids, vec![WORKSPACE.to_string()]);
    assert_eq!(
        principal.workspace_roles,
        BTreeMap::from([(WORKSPACE.to_string(), "owner".to_string())])
    );
    assert_eq!(principal.credential_type.as_deref(), Some("registry_token"));
}

#[test]
fn principal_without_a_role_in_the_token_workspace_is_refused() {
    let roles = BTreeMap::from([("ws-2".to_string(), "owner".to_string())]);
    let result = principal_from_claims(token_claims(WORKSPACE), roles);
    assert!(matches!(result, Err(ApiError::Unauthorized)));
    let empty = principal_from_claims(token_claims(WORKSPACE), BTreeMap::new());
    assert!(matches!(empty, Err(ApiError::Unauthorized)));
}

#[tokio::test]
async fn failed_fetch_does_not_extend_key_trust() {
    let _guard = process_state_guard().await;
    let key = test_key();
    cache_key(&key);
    let fetched_before = lock_cache().as_ref().and_then(|entry| entry.fetched_at);
    assert!(cached_key(KID).is_some());

    record_attempt(None);

    let fetched_after = lock_cache().as_ref().and_then(|entry| entry.fetched_at);
    assert_eq!(fetched_before, fetched_after);
    assert!(cached_key(KID).is_some(), "keys stay usable until the TTL");
    assert!(!may_attempt(), "a failed attempt waits before retrying");
}

#[test]
fn jwks_skips_unreadable_and_non_ed25519_keys() {
    let body = json!({
        "keys": [
            { "kty": "RSA", "kid": "rsa-1", "n": "AQAB", "e": "AQAB" },
            { "kty": "OKP", "crv": "X25519", "kid": "x-1", "x": "AAAA" },
            { "kty": "OKP", "crv": "Ed25519", "x": "missing-kid" },
            { "kty": "OKP", "crv": "Ed25519", "kid": KID, "x": "good" }
        ]
    });
    let keys = parse_ed25519_keys(body.to_string().as_bytes()).expect("set parses");
    assert_eq!(keys.len(), 1);
    assert_eq!(key_for_kid(&keys, KID).as_deref(), Some("good"));
}

#[test]
fn jwks_skips_keys_whose_alg_or_use_is_not_eddsa_or_sig() {
    let body = json!({
        "keys": [
            { "kty": "OKP", "crv": "Ed25519", "kid": "alg-es", "x": "a", "alg": "ES256" },
            { "kty": "OKP", "crv": "Ed25519", "kid": "use-enc", "x": "b", "use": "enc" },
            { "kty": "OKP", "crv": "Ed25519", "kid": "plain", "x": "c" },
            { "kty": "OKP", "crv": "Ed25519", "kid": "full", "x": "d", "alg": "EdDSA", "use": "sig" }
        ]
    });
    let keys = parse_ed25519_keys(body.to_string().as_bytes()).expect("set parses");
    let kids: Vec<&str> = keys.keys().map(String::as_str).collect();
    assert_eq!(kids, vec!["full", "plain"]);
}

#[test]
fn jwks_that_is_not_json_is_an_error() {
    assert!(parse_ed25519_keys(b"<html>").is_err());
}

#[test]
fn missing_api_base_url_disables_scoped_tokens() {
    let env = |key: &str| match key {
        "REGISTRY_TOKEN_ISSUER" => Some(ISSUER.to_string()),
        "REGISTRY_SCOPED_TOKEN_JWKS_URL" => Some("https://auth.example.test/jwks".to_string()),
        _ => None,
    };
    assert!(ScopedTokenConfig::from_lookup(env).is_none());
}

#[test]
fn api_base_url_becomes_audience_without_trailing_slash() {
    let env = |key: &str| match key {
        "REGISTRY_TOKEN_ISSUER" => Some(format!("{ISSUER}/")),
        "REGISTRY_SCOPED_TOKEN_JWKS_URL" => Some("https://auth.example.test/jwks".to_string()),
        "API_BASE_URL" => Some(format!("{AUDIENCE}/")),
        _ => None,
    };
    let config = ScopedTokenConfig::from_lookup(env).expect("all settings set");
    assert_eq!(config.audience, AUDIENCE);
    assert_eq!(config.issuer, ISSUER);
}

#[test]
fn scoped_token_write_is_recorded_with_its_own_credential_type() {
    let origin = WriteOrigin::scoped_token();
    assert_eq!(origin.channel, "api");
    assert_eq!(origin.credential_type, "scoped_token");
    assert_eq!(origin.actor, "unverified");
}

/// Serves one HTTP response with `body` on a local port and returns the JWKS URL.
fn serve_jwks(body: &'static str) -> String {
    let listener = std::net::TcpListener::bind("127.0.0.1:0").expect("bind");
    let url = format!("http://{}/jwks", listener.local_addr().expect("address"));
    std::thread::spawn(move || {
        if let Ok((mut socket, _)) = listener.accept() {
            let mut request = [0; 4096];
            std::io::Read::read(&mut socket, &mut request).expect("read request");
            let response = format!(
                "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                body.len()
            );
            std::io::Write::write_all(&mut socket, response.as_bytes()).expect("write response");
        }
    });
    url
}

#[tokio::test]
async fn cached_key_expires_after_the_key_ttl() {
    let _guard = process_state_guard().await;
    let key = test_key();
    cache_key(&key);
    let now = Instant::now();
    let just_before_ttl = Duration::from_secs(KEY_TTL.as_secs() - 1);
    assert!(cached_key_at(KID, now + just_before_ttl).is_some());
    assert!(cached_key_at(KID, now + KEY_TTL + Duration::from_secs(1)).is_none());
}

#[tokio::test]
async fn fetch_attempts_are_throttled_for_the_refresh_interval() {
    let _guard = process_state_guard().await;
    let key = test_key();
    cache_key(&key);
    let now = Instant::now();
    assert!(!may_attempt_at(now), "a fresh attempt waits before the next fetch");
    let just_before_wait = Duration::from_secs(MIN_REFRESH_INTERVAL.as_secs() - 1);
    assert!(!may_attempt_at(now + just_before_wait));
    assert!(may_attempt_at(now + MIN_REFRESH_INTERVAL + Duration::from_secs(1)));
}

#[tokio::test]
async fn jwks_outage_answers_token_check_not_unauthorized() {
    let _guard = process_state_guard().await;
    let client = reqwest::Client::new();
    // Nothing listens on port 1, so the fetch fails.
    let url = "http://127.0.0.1:1/jwks";
    let first = public_key_for_kid(&client, url, KID).await;
    assert!(matches!(first, Err(ApiError::TokenCheck)));
    let second = public_key_for_kid(&client, url, KID).await;
    assert!(
        matches!(second, Err(ApiError::TokenCheck)),
        "an outage stays a 5xx while the retry waits"
    );
}

#[tokio::test]
async fn bad_jwks_body_answers_token_check() {
    let _guard = process_state_guard().await;
    let client = reqwest::Client::new();
    let result = public_key_for_kid(&client, &serve_jwks("<html>"), KID).await;
    assert!(matches!(result, Err(ApiError::TokenCheck)));
}

#[tokio::test]
async fn jwks_without_the_kid_still_answers_unauthorized() {
    let _guard = process_state_guard().await;
    let client = reqwest::Client::new();
    let result = public_key_for_kid(&client, &serve_jwks(r#"{"keys":[]}"#), KID).await;
    assert!(matches!(result, Err(ApiError::Unauthorized)));
}
