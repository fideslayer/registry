/// Compose an absolute `LangSmith` app URL from a configured base and app path.
pub(super) fn langsmith_app_url(base_url: &str, app_path: &str) -> String {
    if app_path.starts_with("http://") || app_path.starts_with("https://") {
        return app_path.to_string();
    }
    format!(
        "{}/{}",
        base_url.trim_end_matches('/'),
        app_path.trim_start_matches('/')
    )
}
