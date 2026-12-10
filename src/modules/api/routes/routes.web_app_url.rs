use crate::modules::api::service::systems_service::system_github_repository::SystemGithubRepository;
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

/// Builds the enforcement-off page link `<base>/systems/<system_id>/enforcement-off`, or `None` when no base is set.
pub(crate) fn enforcement_off_page_url(
    base: Option<&str>,
    system_id: &str,
    repository: &str,
    pr_number: u64,
    head_sha: &str,
) -> Option<String> {
    let mut url = url::Url::parse(&home_page_url(base)?).ok()?;
    url.path_segments_mut()
        .ok()?
        .extend(["systems", system_id, "enforcement-off"]);
    url.query_pairs_mut()
        .append_pair("repository", repository)
        .append_pair("pr", &pr_number.to_string())
        .append_pair("sha", head_sha);
    Some(url.into())
}

/// Keeps `WEB_APP_URL` only when it is an absolute https URL with a host. Otherwise it is unset.
pub(crate) fn web_app_base(value: Option<&str>) -> Option<String> {
    let raw = value?.trim();
    if raw.is_empty() {
        return None;
    }
    let valid =
        url::Url::parse(raw).is_ok_and(|url| url.scheme() == "https" && url.host_str().is_some());
    if !valid {
        tracing::warn!("WEB_APP_URL is not an absolute https URL; run links are disabled");
        return None;
    }
    Some(raw.to_string())
}

/// Builds the verdict page link `<base>/systems/<system>/runs/<run>/verdict`, or `None` when no base is set.
pub(crate) fn verdict_page_url(base: Option<&str>, system_id: &str, run_id: &str) -> Option<String> {
    home_page_url(base).map(|base| format!("{base}/systems/{system_id}/runs/{run_id}/verdict"))
}

/// Builds the System runs list link `<base>/systems/<system>/runs`, used when no Run exists.
pub(crate) fn system_runs_page_url(base: Option<&str>, system_id: &str) -> Option<String> {
    home_page_url(base).map(|base| format!("{base}/systems/{system_id}/runs"))
}

/// Builds the web app verdict page link from the validated `web_app_url` setting.
pub(crate) fn verdict_page_link(state: &AppState, system_id: &str, run_id: &str) -> Option<String> {
    verdict_page_url(state.settings.web_app_url.as_deref(), system_id, run_id)
}

/// Builds the enforcement-off page link from the validated `web_app_url` setting.
pub(crate) fn enforcement_off_page_link(
    state: &AppState,
    link: &SystemGithubRepository,
    pr_number: u64,
    head_sha: &str,
) -> Option<String> {
    enforcement_off_page_url(
        state.settings.web_app_url.as_deref(),
        &link.system_id,
        &link.repository,
        pr_number,
        head_sha,
    )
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
#[path = "routes.web_app_url_tests.rs"]
mod tests;
