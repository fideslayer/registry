/// The text a client gets for any database failure. It names no table, constraint or driver text.
pub(super) const DB_ERROR_MESSAGE: &str =
    "The server could not save your change. Try again, or contact support.";

/// Logs the driver error and returns the text for the client.
pub(super) fn plain_message(error: &postgres::Error) -> String {
    log_db_error(error);
    DB_ERROR_MESSAGE.to_string()
}

/// Logs the driver error on the server: the SQLSTATE, the message and the constraint. The row detail is
/// left out, because it can hold stored values.
fn log_db_error(error: &postgres::Error) {
    if let Some(db) = error.as_db_error() {
        tracing::error!(
            code = db.code().code(),
            message = db.message(),
            constraint = db.constraint().unwrap_or("-"),
            table = db.table().unwrap_or("-"),
            "database error"
        );
    } else {
        tracing::error!(error = %error, "database error");
    }
}
