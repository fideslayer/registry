use crate::modules::api::service::ApiError;

/// Parses the comma-separated API CORS origin allowlist.
pub(crate) fn parse_cors_allowed_origins(value: Option<&str>) -> Result<Vec<String>, ApiError> {
    let raw = value.unwrap_or("http://localhost:5173,http://127.0.0.1:5173");
    let mut origins = Vec::new();
    for origin in raw
        .split(',')
        .map(str::trim)
        .filter(|origin| !origin.is_empty())
    {
        if origin == "*" {
            return Err(ApiError::Configuration(
                "API_CORS_ALLOWED_ORIGINS cannot include *".to_string(),
            ));
        }
        // Browsers send the serialized origin: lowercase scheme/host, no default port, no path.
        let serialized = url::Url::parse(origin)
            .ok()
            .filter(|url| matches!(url.scheme(), "http" | "https") && url.path() == "/")
            .filter(|url| url.query().is_none() && url.fragment().is_none())
            .map(|url| url.origin().ascii_serialization())
            .ok_or_else(|| {
                ApiError::Configuration(format!(
                    "API_CORS_ALLOWED_ORIGINS contains invalid origin {origin}"
                ))
            })?;
        origins.push(serialized);
    }
    Ok(origins)
}

/// `PostgreSQL` connection URL for the Registry's durable state.
pub(crate) fn database_url(value: Option<&str>) -> String {
    value
        .filter(|url| !url.trim().is_empty())
        .unwrap_or("postgresql://fideslayer_api:fideslayer_api@api-postgres:5432/fideslayer_registry")
        .to_string()
}

/// Reads an environment variable or returns its fallback.
pub(crate) fn env_or(key: &str, fallback: &str) -> String {
    std::env::var(key).unwrap_or_else(|_| fallback.to_string())
}

/// Reads the first non-empty environment variable in priority order.
pub(crate) fn env_first(keys: &[&str]) -> Option<String> {
    keys.iter().find_map(|key| {
        std::env::var(key)
            .ok()
            .filter(|value| !value.trim().is_empty())
    })
}

/// Reads a boolean environment variable or returns its fallback.
pub(crate) fn env_bool(key: &str, fallback: bool) -> bool {
    std::env::var(key)
        .ok()
        .and_then(|value| match value.trim().to_ascii_lowercase().as_str() {
            "true" | "1" | "yes" => Some(true),
            "false" | "0" | "no" => Some(false),
            _ => None,
        })
        .unwrap_or(fallback)
}

/// Normalizes the `LangSmith` API base URL to the API v1 endpoint.
pub(crate) fn langsmith_api_url(endpoint: Option<&str>) -> String {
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