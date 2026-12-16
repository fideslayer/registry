use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use base64::Engine;
use jsonwebtoken::{encode, Algorithm, EncodingKey, Header};
use ring::rand::SystemRandom;
use ring::signature::{Ed25519KeyPair, KeyPair};
use serde_json::{json, Value};

use super::{key_for_kid, verify_claims, ApiError, ScopedTokenConfig};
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
