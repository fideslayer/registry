/// The text a client gets for any database failure. It names no table, constraint or driver text.
pub(super) const DB_ERROR_MESSAGE: &str =
    "The server could not save your change. Try again, or contact support.";

/// Logs the driver error on the server: the SQLSTATE, the message and the constraint. The row detail is
/// left out, because it can hold stored values.
pub(super) fn log_db_error(error: &postgres::Error, trace_id: &str, span_id: &str) {
    if let Some(db) = error.as_db_error() {
        tracing::error!(
            sqlstate = db.code().code(),
            message = db.message(),
            constraint = db.constraint().unwrap_or("-"),
            table = db.table().unwrap_or("-"),
            %trace_id,
            %span_id,
            "database error"
        );
    } else {
        tracing::error!(error = %error, %trace_id, %span_id, "database error");
    }
}
