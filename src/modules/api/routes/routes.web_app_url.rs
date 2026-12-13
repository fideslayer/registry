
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

/// Builds the no-run page link `<base>/systems/<system>/no-run?repository=&pr=&sha=`, used when no Run exists.
pub(crate) fn no_run_page_url(
    base: Option<&str>,
    system_id: &str,
    repository: &str,
    pr: Option<u64>,
    sha: &str,
) -> Option<String> {
    home_page_url(base).map(|base| {
        format!("{base}/systems/{system_id}/no-run{}", pull_request_query(repository, pr, sha))
    })
}

#[path = "routes.web_app_page_links.rs"]
/// Provides the web app page link builders that read the validated setting.
mod page_links;
pub(crate) use page_links::{
    enforcement_off_page_link, no_run_page_link, not_applicable_page_link, run_page_link,
    verdict_page_link,
};

#[cfg(test)]
#[path = "routes.web_app_url_link_tests.rs"]
mod tests;
