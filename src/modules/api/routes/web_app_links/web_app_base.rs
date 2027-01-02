use percent_encoding::{utf8_percent_encode, AsciiSet, NON_ALPHANUMERIC};

/// Path segment bytes that stay as they are; everything else is percent-encoded.
const PATH_SEGMENT: &AsciiSet = &NON_ALPHANUMERIC
    .remove(b'-')
    .remove(b'_')
    .remove(b'.')
    .remove(b'~');

/// Percent-encodes one URL path segment, so an id cannot add path, query or fragment parts.
pub(crate) fn path_segment(value: &str) -> String {
    utf8_percent_encode(value, PATH_SEGMENT).to_string()
}

/// Query value bytes that stay as they are; `/` stays so `owner/name` reads well.
const QUERY_VALUE: &AsciiSet = &PATH_SEGMENT.remove(b'/');

/// Percent-encodes one query value, so it cannot add query parameters or a fragment.
pub(crate) fn query_value(value: &str) -> String {
    utf8_percent_encode(value, QUERY_VALUE).to_string()
}

/// Whether the URL may be a web app base: https, or http on a local host for development.
fn is_web_app_base(url: &url::Url) -> bool {
    let local = matches!(url.host_str(), Some("localhost" | "127.0.0.1" | "[::1]"));
    let scheme_ok = url.scheme() == "https" || (url.scheme() == "http" && local);
    scheme_ok
        && url.host_str().is_some()
        && url.query().is_none()
        && url.fragment().is_none()
        && url.username().is_empty()
        && url.password().is_none()
}

/// Keeps `WEB_APP_URL` only when it is an absolute https URL (or http on localhost) with a host and
/// no query, fragment or credentials. Otherwise it is unset.
pub(crate) fn web_app_base(value: Option<&str>) -> Option<String> {
    let raw = value?.trim();
    if raw.is_empty() {
        return None;
    }
    if !url::Url::parse(raw).is_ok_and(|url| is_web_app_base(&url)) {
        tracing::warn!(
            "WEB_APP_URL is not an absolute https URL (or http on localhost) \
             without query, fragment or credentials; run links are disabled"
        );
        return None;
    }
    Some(raw.to_string())
}

#[cfg(test)]
#[path = "web_app_base_tests.rs"]
mod tests;
