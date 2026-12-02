use std::sync::OnceLock;
use std::time::{SystemTime, UNIX_EPOCH};

use jsonwebtoken::{encode, Algorithm, EncodingKey, Header};

use super::routes_settings_environment::env_first;

/// GitHub REST API base URL when `GITHUB_API_URL` is unset.
pub(crate) const DEFAULT_API_URL: &str = "https://api.github.com";

/// GitHub App settings that turn on check runs. Missing settings keep the feature off.
pub(crate) struct GithubAppConfig {
    /// App id that signs the App JWT.
    pub(crate) app_id: String,
    /// PEM text of the App private key.
    pub(crate) private_key: String,
    /// GitHub REST API base URL without a trailing slash.
    pub(crate) api_url: String,
}

/// Claims of the short-lived App JWT.
#[derive(serde::Serialize)]
struct Claims {
    /// Issued-at time, 60 seconds in the past to allow clock skew.
    iat: u64,
    /// Expiry time, nine minutes after issue.
    exp: u64,
    /// App id.
    iss: String,
}

/// Builds the App settings from raw values. Returns `None` unless the id and key are set.
pub(crate) fn github_app_config_from(
    app_id: Option<String>,
    private_key: Option<String>,
    api_url: Option<String>,
) -> Option<GithubAppConfig> {
    let app_id = app_id.filter(|value| !value.trim().is_empty())?;
    // Env values often keep newlines escaped as two characters.
    let private_key = private_key
        .filter(|value| !value.trim().is_empty())?
        .replace("\\n", "\n");
    let api_url = api_url.unwrap_or_else(|| DEFAULT_API_URL.to_string());
    Some(GithubAppConfig {
        app_id,
        private_key,
        api_url: api_url.trim_end_matches('/').to_string(),
    })
}

/// Reads the App settings once from the environment. `None` means the feature is off.
pub(crate) fn github_app_config() -> Option<&'static GithubAppConfig> {
    static CONFIG: OnceLock<Option<GithubAppConfig>> = OnceLock::new();
    CONFIG
        .get_or_init(|| {
            github_app_config_from(
                env_first(&["GITHUB_APP_ID"]),
                env_first(&["GITHUB_APP_PRIVATE_KEY"]),
                env_first(&["GITHUB_API_URL"]),
            )
        })
        .as_ref()
}

/// Signs the short-lived App JWT with RS256.
pub(crate) fn app_jwt(app: &GithubAppConfig) -> Result<String, String> {
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|error| error.to_string())?
        .as_secs();
    let claims = Claims {
        iat: now.saturating_sub(60),
        exp: now + 540,
        iss: app.app_id.clone(),
    };
    let key =
        EncodingKey::from_rsa_pem(app.private_key.as_bytes()).map_err(|error| error.to_string())?;
    encode(&Header::new(Algorithm::RS256), &claims, &key).map_err(|error| error.to_string())
}

#[cfg(test)]
mod tests {
    use super::github_app_config_from;

    #[test]
    fn missing_app_id_or_key_turns_the_feature_off() {
        let key = Some("key".to_string());
        assert!(github_app_config_from(None, key.clone(), None).is_none());
        assert!(github_app_config_from(Some(" ".to_string()), key, None).is_none());
        assert!(github_app_config_from(Some("1".to_string()), None, None).is_none());
    }
}
