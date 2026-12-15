
/// Builds the web app home link `<base>` (it picks the workspace), or `None` when no base is set.
pub(crate) fn home_page_url(base: Option<&str>) -> Option<String> {
    let base = base?.trim().trim_end_matches('/');
    (!base.is_empty()).then(|| base.to_string())
}

/// Builds the run page link `<base>/runs/<run_id>`, or `None` when no base is set.
pub(crate) fn run_page_url(base: Option<&str>, run_id: &str) -> Option<String> {
    let run_id = path_segment(run_id);
    home_page_url(base).map(|base| format!("{base}/runs/{run_id}"))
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

#[path = "web_app_base/web_app_base.rs"]
/// Validates the `WEB_APP_URL` setting and encodes link path segments.
mod base;
pub(crate) use base::{path_segment, web_app_base};

#[path = "routes.web_app_page_links.rs"]
/// Provides the web app page link builders that read the validated setting.
mod page_links;
pub(crate) use page_links::{
    enforcement_off_page_link, not_applicable_page_link, run_page_link, system_runs_page_link,
    verdict_page_link,
};

#[cfg(test)]
#[path = "routes.web_app_url_link_tests.rs"]
mod tests;
