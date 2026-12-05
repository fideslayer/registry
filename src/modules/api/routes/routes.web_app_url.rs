use crate::modules::api::service::AppState;

/// Builds the web app home link `<base>` (it picks the workspace), or `None` when no base is set.
pub(crate) fn home_page_url(base: Option<&str>) -> Option<String> {
    let base = base?.trim().trim_end_matches('/');
    (!base.is_empty()).then(|| base.to_string())
}

/// Builds the run page link `<base>/runs/<run_id>`, or `None` when no base is set.
pub(crate) fn run_page_url(base: Option<&str>, run_id: &str) -> Option<String> {
    home_page_url(base).map(|base| format!("{base}/runs/{run_id}"))
}

/// Keeps `WEB_APP_URL` only when it is an absolute https URL with a host. Otherwise it is unset.
pub(crate) fn web_app_base(value: Option<&str>) -> Option<String> {
    let raw = value?.trim();
    if raw.is_empty() {
        return None;
    }
    let valid = url::Url::parse(raw).is_ok_and(|url| url.scheme() == "https" && url.host_str().is_some());
    if !valid {
        tracing::warn!("WEB_APP_URL is not an absolute https URL; run links are disabled");
        return None;
    }
    Some(raw.to_string())
}

/// Builds the web app run page link from the validated `web_app_url` setting.
pub(crate) fn run_page_link(state: &AppState, run_id: &str) -> Option<String> {
    run_page_url(state.settings.web_app_url.as_deref(), run_id)
}

/// Builds the web app home link from the validated `web_app_url` setting.
pub(crate) fn home_page_link(state: &AppState) -> Option<String> {
    home_page_url(state.settings.web_app_url.as_deref())
}

#[cfg(test)]
mod tests {
    use super::{home_page_url, run_page_url, web_app_base};
    #[test]
    fn run_page_url_needs_a_base_and_trims_trailing_slashes() {
        assert_eq!(run_page_url(None, "run-1"), None);
        assert_eq!(run_page_url(Some("  "), "run-1"), None);
        assert_eq!(
            run_page_url(Some("https://app.example.com/"), "run-1"),
            Some("https://app.example.com/runs/run-1".to_string())
        );
    }
    #[test]
    fn home_page_url_needs_a_base_and_trims_trailing_slashes() {
        assert_eq!(home_page_url(None), None);
        assert_eq!(home_page_url(Some("  ")), None);
        assert_eq!(
            home_page_url(Some("https://app.example.com/")),
            Some("https://app.example.com".to_string())
        );
    }
    #[test]
    fn web_app_base_accepts_only_absolute_https_urls() {
        assert_eq!(web_app_base(None), None);
        assert_eq!(web_app_base(Some("  ")), None);
        assert_eq!(
            web_app_base(Some(" https://app.example.com/ ")),
            Some("https://app.example.com/".to_string())
        );
        for invalid in ["http://app.example.com", "app.example.com", "https://", "ftp://app.example.com"] {
            assert_eq!(web_app_base(Some(invalid)), None, "{invalid}");
        }
    }
}
