use super::{
    enforcement_off_page_url, no_run_page_url, not_applicable_page_url, run_page_url,
    verdict_page_url,
};
use crate::modules::api::service::AppState;

/// Builds the web app verdict page link from the validated `web_app_url` setting.
pub(crate) fn verdict_page_link(
    state: &AppState,
    system_id: &str,
    run_id: &str,
    repository: &str,
    pr: Option<u64>,
    sha: &str,
) -> Option<String> {
    verdict_page_url(
        state.settings.web_app_url.as_deref(),
        system_id,
        run_id,
        repository,
        pr,
        sha,
    )
}

/// Builds the web app not-applicable page link from the validated `web_app_url` setting.
pub(crate) fn not_applicable_page_link(
    state: &AppState,
    system_id: &str,
    repository: &str,
    pr: Option<u64>,
    sha: &str,
) -> Option<String> {
    not_applicable_page_url(
        state.settings.web_app_url.as_deref(),
        system_id,
        repository,
        pr,
        sha,
    )
}

/// Builds the web app enforcement-off page link from the validated `web_app_url` setting.
pub(crate) fn enforcement_off_page_link(
    state: &AppState,
    system_id: &str,
    repository: &str,
    pr: u64,
    head_sha: &str,
) -> Option<String> {
    enforcement_off_page_url(
        state.settings.web_app_url.as_deref(),
        system_id,
        repository,
        pr,
        head_sha,
    )
}

/// Builds the web app no-run page link from the validated `web_app_url` setting.
pub(crate) fn no_run_page_link(
    state: &AppState,
    system_id: &str,
    repository: &str,
    pr: Option<u64>,
    sha: &str,
) -> Option<String> {
    no_run_page_url(
        state.settings.web_app_url.as_deref(),
        system_id,
        repository,
        pr,
        sha,
    )
}

/// Builds the web app run page link from the validated `web_app_url` setting.
pub(crate) fn run_page_link(state: &AppState, run_id: &str) -> Option<String> {
    run_page_url(state.settings.web_app_url.as_deref(), run_id)
}
