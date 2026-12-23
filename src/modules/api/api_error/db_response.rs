/// The text a client gets for any database failure. It names no table, constraint or driver text.
pub(super) const DB_ERROR_MESSAGE: &str =
    "The server could not save your change. Try again, or contact support.";

/// The text a client gets for a failed database read. A read changes nothing, so it says so.
pub(super) const DB_READ_ERROR_MESSAGE: &str =
    "The server could not read the data. Try again later, or contact support.";

/// Logs the driver error under `trace_id` and returns the text for the client.
pub(super) fn plain_message(error: &postgres::Error, trace_id: &str) -> String {
    log_db_error(error, trace_id, "write");
    DB_ERROR_MESSAGE.to_string()
}

/// Logs the driver error under `trace_id` and returns the read text for the client.
pub(super) fn plain_read_message(error: &postgres::Error, trace_id: &str) -> String {
    log_db_error(error, trace_id, "read");
    DB_READ_ERROR_MESSAGE.to_string()
}

/// Logs the driver error on the server: the SQLSTATE, the message and the constraint. The row detail is
/// left out, because it can hold stored values.
fn log_db_error(error: &postgres::Error, trace_id: &str, operation: &str) {
    if let Some(db) = error.as_db_error() {
        tracing::error!(
            trace_id,
            code = db.code().code(),
            message = db.message(),
            constraint = db.constraint().unwrap_or("-"),
            table = db.table().unwrap_or("-"),
            operation,
            "database error"
        );
    } else {
        tracing::error!(trace_id, error = %error, operation, "database error");
    }
}
