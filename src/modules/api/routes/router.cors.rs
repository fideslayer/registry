use axum::http::{header, HeaderValue, Method};
use tower_http::cors::{AllowOrigin, CorsLayer};

/// Builds a restrictive CORS layer from configured browser origins.
pub(super) fn cors_layer(allowed_origins: &[String]) -> CorsLayer {
    let origins = allowed_origins
        .iter()
        .filter_map(|origin| origin.parse::<HeaderValue>().ok())
        .collect::<Vec<_>>();
    CorsLayer::new()
        .allow_origin(AllowOrigin::list(origins))
        .allow_methods([Method::GET, Method::POST, Method::PUT, Method::DELETE])
        .allow_headers(allowed_request_headers())
}

/// Returns the browser request headers allowed by the protected API CORS policy.
pub(crate) const fn allowed_request_headers() -> [header::HeaderName; 3] {
    [
        header::AUTHORIZATION,
        header::CONTENT_TYPE,
        header::HeaderName::from_static("traceparent"),
    ]
}
