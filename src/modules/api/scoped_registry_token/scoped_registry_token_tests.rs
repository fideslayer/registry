use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use base64::Engine;
use jsonwebtoken::{encode, Algorithm, EncodingKey, Header};
use ring::rand::SystemRandom;
use ring::signature::{Ed25519KeyPair, KeyPair};
use serde_json::{json, Value};

use super::{key_for_kid, parse_ed25519_keys, verify_claims, ApiError, ScopedTokenConfig};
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
        jwks_url: "unused".to_string(),
        audience: AUDIENCE.to_string(),
    }
}

/// Reports whether verification rejected the token with 401.
fn rejected(result: &Result<String, ApiError>) -> bool {
    matches!(result, Err(ApiError::Unauthorized))
}

#[test]
fn valid_token_returns_subject() {
    let key = test_key();
    let token = sign(&key, KID, &claims(600, AUDIENCE, ISSUER, WORKSPACE));
    let result = verify_claims(&token, &key.public_x, &config(), WORKSPACE);
    assert_eq!(result.expect("valid token"), "user-1");
}

#[test]
fn wrong_audience_is_rejected() {
    let key = test_key();
    let token = sign(&key, KID, &claims(600, "https://other.test", ISSUER, WORKSPACE));
    assert!(rejected(&verify_claims(&token, &key.public_x, &config(), WORKSPACE)));
}

#[test]
fn wrong_workspace_is_rejected() {
    let key = test_key();
    let token = sign(&key, KID, &claims(600, AUDIENCE, ISSUER, "ws-2"));
    assert!(rejected(&verify_claims(&token, &key.public_x, &config(), WORKSPACE)));
}

#[test]
fn wrong_issuer_is_rejected() {
    let key = test_key();
    let token = sign(&key, KID, &claims(600, AUDIENCE, "https://evil.test", WORKSPACE));
    assert!(rejected(&verify_claims(&token, &key.public_x, &config(), WORKSPACE)));
}

#[test]
fn expired_token_is_rejected() {
    let key = test_key();
    let token = sign(&key, KID, &claims(-120, AUDIENCE, ISSUER, WORKSPACE));
    assert!(rejected(&verify_claims(&token, &key.public_x, &config(), WORKSPACE)));
}

#[test]
fn unknown_kid_has_no_key() {
    let key = test_key();
    let keys = std::iter::once((KID.to_string(), key.public_x)).collect();
    assert!(key_for_kid(&keys, "registry-token-2").is_none());
    assert!(key_for_kid(&keys, KID).is_some());
}

#[test]
fn bad_signature_is_rejected() {
    let signer = test_key();
    let other = test_key();
    let token = sign(&signer, KID, &claims(600, AUDIENCE, ISSUER, WORKSPACE));
    assert!(rejected(&verify_claims(&token, &other.public_x, &config(), WORKSPACE)));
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
