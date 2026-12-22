use axum::{
    body::to_bytes,
    http::{header, StatusCode},
    response::{IntoResponse, Response},
    Json,
};

use super::{
    mapping::{SERVER_FAULT, SIGN_IN_REFUSED},
    ErrorCode, ErrorResponse,
};

/// The most of a server fault text that goes to the log.
const MAX_LOGGED_BYTES: usize = 4096;

/// The text for a status that reached the caller without a JSON body.
fn message(status: StatusCode) -> &'static str {
    match status {
        StatusCode::UNAUTHORIZED => SIGN_IN_REFUSED,
        StatusCode::NOT_FOUND => "We could not find that. Check the address or ID, then try again.",
        StatusCode::METHOD_NOT_ALLOWED => "This address does not support that method. Check the API documentation.",
        StatusCode::PAYLOAD_TOO_LARGE => "The request is too large. Send less data, then try again.",
        StatusCode::UNSUPPORTED_MEDIA_TYPE => "Send the request body as JSON with `Content-Type: application/json`.",
        StatusCode::UNPROCESSABLE_ENTITY => "Some fields are missing or have the wrong type. Check the API documentation, then try again.",
        _ if status.is_server_error() => SERVER_FAULT,
        _ => "The request could not be read. Check the address and body, then try again.",
    }
}

/// Response layer: rewrites every error answer that is not JSON (extractor and body-limit
/// rejections, unknown routes, bare status codes) into [`ErrorResponse`]. The status stays.
pub(crate) async fn error_body(response: Response) -> Response {
    let status = response.status();
    let json = response
        .headers()
        .get(header::CONTENT_TYPE)
        .is_some_and(|value| value.as_bytes().starts_with(b"application/json"));
    if json || !(status.is_client_error() || status.is_server_error()) {
        return response;
    }
    // The rejection text can quote request values, so only a server fault logs it.
    let (mut parts, rejected) = response.into_parts();
    let body = ErrorResponse::new(ErrorCode::for_status(status), message(status));
    let (code, trace_id, span_id) = (body.code, &body.trace_id, &body.span_id);
    if status.is_server_error() {
        let detail = to_bytes(rejected, MAX_LOGGED_BYTES).await.unwrap_or_default();
        let detail = String::from_utf8_lossy(&detail);
        tracing::error!(%detail, ?code, %trace_id, %span_id, "request failed");
    } else {
        tracing::info!(status = status.as_u16(), ?code, %trace_id, %span_id, "request rejected");
    }
    let mut mapped = Json(body).into_response();
    parts.headers.remove(header::CONTENT_TYPE);
    parts.headers.remove(header::CONTENT_LENGTH);
    mapped.headers_mut().extend(parts.headers);
    *mapped.status_mut() = status;
    mapped
}
