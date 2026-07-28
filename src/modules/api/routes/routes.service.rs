use std::path::PathBuf;

use super::ApiError;

#[derive(Debug, Clone)]
/// Settings data used by the product API server.
pub struct Settings {
    /// Bind addr value for this API data type.
    pub bind_addr: String,
    /// Database path value for this API data type.
    pub database_path: PathBuf,
    /// Artifacts dir value for this API data type.
    pub artifacts_dir: PathBuf,
    /// Manager base url value for this API data type.
    pub manager_base_url: String,
    /// `LangSmith` API key value for trace lookup.
    pub langsmith_api_key: Option<String>,
    /// `LangSmith` API url value for trace lookup.
    pub langsmith_api_url: String,
}

impl Settings {
    /// Builds API settings from environment variables.
    ///
    /// # Errors
    ///
    /// Returns an error if settings validation starts depending on fallible
    /// environment parsing in the future.
    pub fn from_env() -> Result<Self, ApiError> {
        Ok(Self {
            bind_addr: env_or("API_BIND_ADDR", "127.0.0.1:8787"),
            database_path: PathBuf::from(env_or("API_DATABASE_PATH", "data/api.sqlite3")),
            artifacts_dir: PathBuf::from(env_or("API_ARTIFACTS_DIR", "data/artifacts")),
            manager_base_url: env_or("API_MANAGER_BASE_URL", "http://127.0.0.1:5790")
                .trim_end_matches('/')
                .to_string(),
            langsmith_api_key: Some(require_langsmith_api_key(env_first(&[
                "LANGSMITH_PI_API_KEY",
                "LANGSMITH_API_KEY",
                "LANGCHAIN_API_KEY",
            ]))?),
            langsmith_api_url: langsmith_api_url(
                env_first(&[
                    "LANGSMITH_PI_ENDPOINT",
                    "LANGSMITH_ENDPOINT",
                    "LANGCHAIN_ENDPOINT",
                ])
                .as_deref(),
            ),
        })
    }
}

/// Env or operation for the product API server.
fn env_or(key: &str, fallback: &str) -> String {
    std::env::var(key).unwrap_or_else(|_| fallback.to_string())
}

/// Env first operation for the product API server.
fn env_first(keys: &[&str]) -> Option<String> {
    keys.iter().find_map(|key| {
        std::env::var(key)
            .ok()
            .filter(|value| !value.trim().is_empty())
    })
}

/// Langsmith API url operation for the product API server.
pub(super) fn langsmith_api_url(endpoint: Option<&str>) -> String {
    let base = endpoint
        .filter(|value| !value.trim().is_empty())
        .unwrap_or("https://api.smith.langchain.com")
        .trim_end_matches('/');
    if base.ends_with("/api/v1") {
        base.to_string()
    } else {
        format!("{base}/api/v1")
    }
}

/// Requires a `LangSmith` API key for trace lookup.
pub(super) fn require_langsmith_api_key(value: Option<String>) -> Result<String, ApiError> {
    value
        .filter(|api_key| !api_key.trim().is_empty())
        .ok_or_else(|| ApiError::Configuration("LANGSMITH_API_KEY is required".to_string()))
}
