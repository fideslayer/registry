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

/// Query string that names the pull request, or empty when the PR number is unknown.
fn pull_request_query(repository: &str, pr: Option<u64>, sha: &str) -> String {
    pr.map_or_else(String::new, |pr| format!("?repository={repository}&pr={pr}&sha={sha}"))
}

/// Builds the verdict page link `<base>/systems/<system>/runs/<run>/verdict?repository=&pr=&sha=`.
pub(crate) fn verdict_page_url(
    base: Option<&str>,
    system_id: &str,
    run_id: &str,
    repository: &str,
    pr: Option<u64>,
    sha: &str,
) -> Option<String> {
    home_page_url(base).map(|base| {
        format!("{base}/systems/{system_id}/runs/{run_id}/verdict{}", pull_request_query(repository, pr, sha))
    })
}

/// Builds the not-applicable page link `<base>/systems/<system>/not-applicable?repository=&pr=&sha=`.
pub(crate) fn not_applicable_page_url(
    base: Option<&str>,
    system_id: &str,
    repository: &str,
    pr: Option<u64>,
    sha: &str,
) -> Option<String> {
    home_page_url(base).map(|base| {
        format!("{base}/systems/{system_id}/not-applicable{}", pull_request_query(repository, pr, sha))
    })
}

/// Builds the enforcement-off page link that names the pull request, or `None` when no base is set.
pub(crate) fn enforcement_off_page_url(
    base: Option<&str>,
    system_id: &str,
    repository: &str,
    pr: u64,
    head_sha: &str,
) -> Option<String> {
    home_page_url(base).map(|base| {
        format!("{base}/systems/{system_id}/enforcement-off?repository={repository}&pr={pr}&sha={head_sha}")
    })
}

/// Builds the System runs list link `<base>/systems/<system>/runs`, used when no Run exists.
pub(crate) fn system_runs_page_url(base: Option<&str>, system_id: &str) -> Option<String> {
    home_page_url(base).map(|base| format!("{base}/systems/{system_id}/runs"))
}

/// Builds the web app verdict page link from the validated `web_app_url` setting.
pub(crate) fn verdict_page_link(
    state: &AppState,
    system_id: &str,
    run_id: &str,
    repository: &str,
    pr: Option<u64>,
    sha: &str,
) -> Option<String> {
    verdict_page_url(state.settings.web_app_url.as_deref(), system_id, run_id, repository, pr, sha)
}

/// Builds the web app not-applicable page link from the validated `web_app_url` setting.
pub(crate) fn not_applicable_page_link(
    state: &AppState,
    system_id: &str,
    repository: &str,
    pr: Option<u64>,
    sha: &str,
) -> Option<String> {
    not_applicable_page_url(state.settings.web_app_url.as_deref(), system_id, repository, pr, sha)
}

/// Builds the web app enforcement-off page link from the validated `web_app_url` setting.
pub(crate) fn enforcement_off_page_link(
    state: &AppState,
    system_id: &str,
    repository: &str,
    pr: u64,
    head_sha: &str,
) -> Option<String> {
    enforcement_off_page_url(state.settings.web_app_url.as_deref(), system_id, repository, pr, head_sha)
}

/// Builds the web app System runs list link from the validated `web_app_url` setting.
pub(crate) fn system_runs_page_link(state: &AppState, system_id: &str) -> Option<String> {
    system_runs_page_url(state.settings.web_app_url.as_deref(), system_id)
}

/// Builds the web app run page link from the validated `web_app_url` setting.
pub(crate) fn run_page_link(state: &AppState, run_id: &str) -> Option<String> {
    run_page_url(state.settings.web_app_url.as_deref(), run_id)
}

#[cfg(test)]
mod tests {
    use super::{
        enforcement_off_page_url, home_page_url, not_applicable_page_url, run_page_url,
        system_runs_page_url, verdict_page_url, web_app_base,
    };

    #[test]
    fn page_links_use_the_web_routes_and_need_a_base() {
        assert_eq!(verdict_page_url(None, "sys-1", "run-1", "acme/web", Some(803), "4b326d5"), None);
        assert_eq!(
            verdict_page_url(Some("https://app.example.com/"), "sys-1", "run-1", "acme/web", Some(803), "4b326d5"),
            Some("https://app.example.com/systems/sys-1/runs/run-1/verdict?repository=acme/web&pr=803&sha=4b326d5".to_string())
        );
        assert_eq!(
            verdict_page_url(Some("https://app.example.com"), "sys-1", "run-1", "acme/web", None, "4b326d5"),
            Some("https://app.example.com/systems/sys-1/runs/run-1/verdict".to_string())
        );
        assert_eq!(
            not_applicable_page_url(Some("https://app.example.com"), "sys-1", "acme/web", Some(7), "4b326d5"),
            Some("https://app.example.com/systems/sys-1/not-applicable?repository=acme/web&pr=7&sha=4b326d5".to_string())
        );
        assert_eq!(
            enforcement_off_page_url(Some("https://app.example.com"), "sys-1", "acme/web", 803, "4b326d5"),
            Some(
                "https://app.example.com/systems/sys-1/enforcement-off?repository=acme/web&pr=803&sha=4b326d5"
                    .to_string()
            )
        );
        assert_eq!(
            system_runs_page_url(Some("https://app.example.com"), "sys-1"),
            Some("https://app.example.com/systems/sys-1/runs".to_string())
        );
    }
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
