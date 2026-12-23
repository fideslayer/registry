use axum::{
    body::Body,
    http::{header, Request},
    routing::get,
    Router,
};
use tower::ServiceExt as _;

use super::json_compression_layer;

/// Asks for gzip and returns the content encoding of a large body of the given type.
async fn encoding_of(content_type: &'static str) -> Option<String> {
    let app = Router::new()
        .route(
            "/",
            get(move || async move { ([(header::CONTENT_TYPE, content_type)], "a".repeat(4096)) }),
        )
        .layer(json_compression_layer());
    let request = Request::get("/")
        .header(header::ACCEPT_ENCODING, "gzip")
        .body(Body::empty())
        .expect("request");
    let response = app.oneshot(request).await.expect("response");
    response
        .headers()
        .get(header::CONTENT_ENCODING)
        .and_then(|value| value.to_str().ok())
        .map(str::to_owned)
}

#[tokio::test]
async fn compresses_json_and_leaves_downloads_alone() {
    assert_eq!(
        encoding_of("application/json").await.as_deref(),
        Some("gzip")
    );
    assert_eq!(encoding_of("video/webm").await, None);
    assert_eq!(encoding_of("application/octet-stream").await, None);
}
