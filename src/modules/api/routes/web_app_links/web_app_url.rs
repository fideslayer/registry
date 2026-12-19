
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

#[path = "web_app_base.rs"]
/// Validates the `WEB_APP_URL` setting and encodes link path segments.
mod base;
pub(crate) use base::{path_segment, query_value, web_app_base};

#[path = "web_app_page_urls.rs"]
/// Provides the web app page URL builders for pull request links.
mod page_urls;
pub(crate) use page_urls::{
    enforcement_off_page_url, no_run_page_url, not_applicable_page_url, verdict_page_url,
};

#[path = "web_app_page_links.rs"]
/// Provides the web app page link builders that read the validated setting.
mod page_links;
pub(crate) use page_links::{
    enforcement_off_page_link, no_run_page_link, not_applicable_page_link, run_page_link,
    verdict_page_link,
};

#[cfg(test)]
#[path = "web_app_url_link_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "web_app_url_base_and_encoding_tests.rs"]
mod base_and_encoding_tests;
