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
        if !origin.starts_with("http://") && !origin.starts_with("https://") {
            return Err(ApiError::Configuration(format!(
                "API_CORS_ALLOWED_ORIGINS contains invalid origin {origin}"
            )));
        }
        origins.push(origin.trim_end_matches('/').to_string());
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

/// Builds the web app run page link `<base>/runs/<run_id>`, or `None` when no base is set.
pub(crate) fn run_page_url(base: Option<&str>, run_id: &str) -> Option<String> {
    let base = base?.trim().trim_end_matches('/');
    (!base.is_empty()).then(|| format!("{base}/runs/{run_id}"))
}

/// Builds the run page link from the `WEB_APP_URL` setting. `None` keeps today's output.
pub(crate) fn run_page_link(run_id: &str) -> Option<String> {
    run_page_url(env_first(&["WEB_APP_URL"]).as_deref(), run_id)
}

#[cfg(test)]
mod tests {
    use super::run_page_url;

    #[test]
    fn run_page_url_needs_a_base_and_trims_trailing_slashes() {
        assert_eq!(run_page_url(None, "run-1"), None);
        assert_eq!(run_page_url(Some("  "), "run-1"), None);
        assert_eq!(
            run_page_url(Some("https://app.example.com/"), "run-1"),
            Some("https://app.example.com/runs/run-1".to_string())
        );
    }
}
