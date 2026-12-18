use std::time::{SystemTime, UNIX_EPOCH};

use hmac::{Hmac, KeyInit, Mac};
use sha2::Sha256;

use crate::modules::api::service::ApiError;

/// Lifetime of one signed artifact link, in seconds.
pub(crate) const SIGNED_URL_TTL_SECS: u64 = 300;

/// Environment variable with the HMAC key for signed artifact links. Unset disables them.
pub(crate) const SIGNING_KEY_ENV: &str = "REGISTRY_ARTIFACT_URL_KEY";

/// Shortest accepted signing key, in bytes.
const MIN_KEY_BYTES: usize = 32;

/// Reads the signing key. Returns `None` when the variable is unset or shorter than `MIN_KEY_BYTES`.
pub(crate) fn signing_key() -> Option<String> {
    std::env::var(SIGNING_KEY_ENV)
        .ok()
        .filter(|key| key.len() >= MIN_KEY_BYTES)
}

/// Fails startup when the signing key is set but too short. An unset key is allowed.
///
/// # Errors
///
/// Returns a configuration error when `REGISTRY_ARTIFACT_URL_KEY` is set and shorter than 32 bytes.
pub(crate) fn validate_signing_key_env() -> Result<(), ApiError> {
    match std::env::var(SIGNING_KEY_ENV) {
        Ok(key) if !key.is_empty() && key.len() < MIN_KEY_BYTES => Err(ApiError::Configuration(
            format!("{SIGNING_KEY_ENV} must be at least {MIN_KEY_BYTES} bytes"),
        )),
        _ => Ok(()),
    }
}

/// Current Unix time in seconds. A clock before 1970 maps to the maximum, so links fail closed.
pub(crate) fn now_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(u64::MAX, |elapsed| elapsed.as_secs())
}

/// Returns the lowercase hex HMAC-SHA256 that binds one artifact link.
pub(crate) fn sign(key: &str, workspace_id: &str, artifact: &str, expires_at: u64) -> String {
    hex::encode(mac(key, workspace_id, artifact, expires_at).finalize().into_bytes())
}

/// Returns `true` only for a correct signature on a link that has not expired.
pub(crate) fn verify(
    key: &str,
    workspace_id: &str,
    artifact: &str,
    expires_at: u64,
    signature: &str,
    now: u64,
) -> bool {
    let Ok(tag) = hex::decode(signature) else {
        return false;
    };
    now < expires_at
        && mac(key, workspace_id, artifact, expires_at)
            .verify_slice(&tag)
            .is_ok()
}

/// Builds the keyed MAC over the link fields, encoded as a JSON array so field boundaries stay unambiguous.
fn mac(key: &str, workspace_id: &str, artifact: &str, expires_at: u64) -> Hmac<Sha256> {
    let mut mac = Hmac::<Sha256>::new_from_slice(key.as_bytes())
        .expect("HMAC accepts keys of any length");
    let message = serde_json::to_string(&(workspace_id, artifact, expires_at)).unwrap_or_default();
    mac.update(message.as_bytes());
    mac
}

/// Serializes tests that set or remove `REGISTRY_ARTIFACT_URL_KEY`, which is process-wide.
#[cfg(test)]
pub(crate) fn env_lock() -> &'static tokio::sync::Mutex<()> {
    static LOCK: std::sync::OnceLock<tokio::sync::Mutex<()>> = std::sync::OnceLock::new();
    LOCK.get_or_init(|| tokio::sync::Mutex::new(()))
}

#[cfg(test)]
mod tests {
    use super::{
        env_lock, sign, validate_signing_key_env, verify, SIGNED_URL_TTL_SECS, SIGNING_KEY_ENV,
    };

    const KEY: &str = "test-signing-key";
    const NOW: u64 = 1_000;
    const ARTIFACT: &str = "run-1/playwright/trace.zip";

    /// Returns the expiry and signature of a fresh link for `workspace` and `artifact`.
    fn link(workspace: &str, artifact: &str) -> (u64, String) {
        let expires_at = NOW + SIGNED_URL_TTL_SECS;
        (expires_at, sign(KEY, workspace, artifact, expires_at))
    }

    #[test]
    fn valid_link_verifies_before_expiry() {
        let (expires_at, signature) = link("ws-1", ARTIFACT);
        assert!(verify(KEY, "ws-1", ARTIFACT, expires_at, &signature, NOW));
    }

    #[test]
    fn expired_link_is_rejected() {
        let (expires_at, signature) = link("ws-1", ARTIFACT);
        assert!(!verify(KEY, "ws-1", ARTIFACT, expires_at, &signature, expires_at));
    }

    #[test]
    fn tampered_signature_or_expiry_is_rejected() {
        let (expires_at, signature) = link("ws-1", ARTIFACT);
        let mut flipped = signature.clone();
        flipped.replace_range(0..1, if signature.starts_with('0') { "1" } else { "0" });
        assert!(!verify(KEY, "ws-1", ARTIFACT, expires_at, &flipped, NOW));
        assert!(!verify(KEY, "ws-1", ARTIFACT, expires_at + 1, &signature, NOW));
        assert!(!verify(KEY, "ws-1", ARTIFACT, expires_at, "", NOW));
    }

    #[test]
    fn link_for_another_artifact_is_rejected() {
        let (expires_at, signature) = link("ws-1", ARTIFACT);
        assert!(!verify(KEY, "ws-1", "run-1/agent.log", expires_at, &signature, NOW));
    }

    #[test]
    fn link_for_another_workspace_is_rejected() {
        let (expires_at, signature) = link("ws-1", ARTIFACT);
        assert!(!verify(KEY, "ws-2", ARTIFACT, expires_at, &signature, NOW));
    }

    #[test]
    fn link_signed_with_another_key_is_rejected() {
        let (expires_at, signature) = link("ws-1", ARTIFACT);
        assert!(!verify("other-key", "ws-1", ARTIFACT, expires_at, &signature, NOW));
    }

    #[test]
    fn short_signing_key_fails_startup_validation() {
        let _guard = env_lock().blocking_lock();
        std::env::set_var(SIGNING_KEY_ENV, "too-short");
        assert!(validate_signing_key_env().is_err());
        std::env::set_var(SIGNING_KEY_ENV, "k".repeat(32));
        assert!(validate_signing_key_env().is_ok());
        std::env::remove_var(SIGNING_KEY_ENV);
        assert!(validate_signing_key_env().is_ok());
    }
}
