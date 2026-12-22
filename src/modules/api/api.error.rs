#[path = "api_error/response/body.rs"]
/// The JSON error body and the ids that tie it to the server logs.
mod body;
#[path = "api_error/response/code.rs"]
/// Stable error codes.
mod code;
#[path = "api_error/db_response.rs"]
/// The plain database error text and the server-side log of the driver error.
mod db_response;
#[path = "api_error/response/mapping.rs"]
/// The one mapping from an error to its status, code, message and log line.
mod mapping;
#[path = "api_error/response/rejection.rs"]
/// Gives the same JSON body to rejections that never reach `ApiError`.
mod rejection;
#[cfg(test)]
#[path = "api_error/tests/tests.rs"]
mod tests;
#[path = "api_error/response/respond.rs"]
/// Turns an error into its response and log line.
mod respond;
#[path = "api_error/response/message.rs"]
/// The text a caller may read.
mod message;
#[path = "api_error/response/resource.rs"]
/// The kinds of thing that can be missing.
mod resource;
#[path = "api_error/variants.rs"]
/// The API error states.
mod variants;
#[path = "api_error/upstream.rs"]
/// Reads Auth Service refusals.
mod upstream;

pub(crate) use body::ErrorResponse;
pub(crate) use code::ErrorCode;
pub(crate) use rejection::error_body;
pub(crate) use resource::Resource;
pub(crate) use upstream::{refused_credential, upstream_message};
pub use variants::ApiError;
