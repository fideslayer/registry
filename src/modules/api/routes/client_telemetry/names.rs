use std::sync::LazyLock;

use utoipa::OpenApi;

#[path = "page_routes.rs"]
/// Lists the web app page templates.
mod page_routes;

use crate::modules::api::service::TypedEndpointsOpenApi;

/// Agent receipts, runtime load, app errors and the browser auto-instrumentation names.
#[rustfmt::skip]
const SPAN_NAMES: [&str; 39] = [
    "agent.browser.initialized", "agent.browser.submitted", "agent.browser.started",
    "agent.browser.first_content", "agent.browser.dom_received", "agent.browser.completed",
    "agent.browser.empty", "agent.browser.failed", "agent.browser.aborted",
    "agent.browser.interrupted", "agent.browser.finalized_unknown", "agent.browser.stalled",
    "agent.browser.receipt_missing", "agent.browser.disposed", "agent.browser.history_loaded",
    "agent.browser.history_mismatch", "agent.browser.history_expected_unknown",
    "agent.browser.history_missing", "agent.browser.history_replaced",
    "agent.runtime.load_failed", "app.error", "documentLoad", "documentFetch", "resourceFetch",
    "GET", "HEAD", "POST", "PUT", "PATCH", "DELETE", "OPTIONS", "HTTP GET", "HTTP HEAD",
    "HTTP POST", "HTTP PUT", "HTTP PATCH", "HTTP DELETE", "HTTP OPTIONS",
    // The web app renames each span that is not an agent event before it exports it.
    "browser.request",
];

/// HTTP methods.
pub(super) const METHODS: [&str; 7] = ["GET", "HEAD", "POST", "PUT", "PATCH", "DELETE", "OPTIONS"];

/// Failure codes.
#[rustfmt::skip]
pub(super) const ERROR_CODES: [&str; 11] = [
    "unhandled_exception", "unhandled_rejection", "render_error", "http_error", "network_error",
    "timeout", "aborted", "agent_runtime_load_failed", "agent_run_failed", "auth_token_failed",
    "unknown",
];

/// JavaScript error class names.
#[rustfmt::skip]
pub(super) const ERROR_TYPES: [&str; 13] = [
    "Error", "TypeError", "RangeError", "ReferenceError", "SyntaxError", "URIError", "EvalError",
    "AggregateError", "AbortError", "TimeoutError", "NetworkError", "ChunkLoadError", "Unknown",
];

/// Registry API path templates, read from this service's own `OpenAPI` document.
static API_PATHS: LazyLock<utoipa::openapi::Paths> =
    LazyLock::new(|| TypedEndpointsOpenApi::openapi().paths);

/// Whether the span name is in the fixed list.
pub(super) fn is_span_name(name: &str) -> bool {
    SPAN_NAMES.contains(&name)
}

/// Whether the value is a web page template or a Registry API path template.
pub(super) fn is_route(route: &str) -> bool {
    API_PATHS.paths.contains_key(route) || page_routes::is_page(route)
}
