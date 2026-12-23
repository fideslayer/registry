use axum::http::{header, Extensions, HeaderMap, StatusCode, Version};
use tower_http::compression::{
    predicate::{And, SizeAbove},
    CompressionLayer, Predicate as _,
};

/// Signature of the content check that the compression layer runs on each response.
type ContentCheck = fn(StatusCode, Version, &HeaderMap, &Extensions) -> bool;

/// Builds gzip compression for JSON responses only.
///
/// Artifact downloads keep their length and byte ranges, so video seeking still works.
pub(super) fn json_compression_layer() -> CompressionLayer<And<SizeAbove, ContentCheck>> {
    let json: ContentCheck = is_json;
    CompressionLayer::new().compress_when(SizeAbove::default().and(json))
}

/// Returns whether the response body is JSON.
fn is_json(_: StatusCode, _: Version, headers: &HeaderMap, _: &Extensions) -> bool {
    headers
        .get(header::CONTENT_TYPE)
        .is_some_and(|value| value.as_bytes().starts_with(b"application/json"))
}

#[cfg(test)]
#[path = "compression_tests.rs"]
mod tests;
