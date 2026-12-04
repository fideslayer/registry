use super::ApiError;

/// Runs a synchronous `PostgreSQL` operation outside Tokio runtime context.
///
/// `postgres::Client` owns an internal Tokio runtime and calls `block_on` while
/// querying. Axum handlers already execute inside Tokio, so the operation must
/// run on a separate OS thread to avoid a nested-runtime panic.
pub(crate) fn run_db<T>(
    operation: impl FnOnce() -> Result<T, ApiError> + Send,
) -> Result<T, ApiError>
where
    T: Send,
{
    std::thread::scope(|scope| {
        scope.spawn(operation).join().map_err(|_panic| {
            ApiError::Configuration("database operation worker panicked".to_string())
        })?
    })
}

#[cfg(test)]
mod tests {
    use super::run_db;

    #[tokio::test]
    async fn runs_database_operation_outside_the_callers_tokio_runtime() {
        let observed_runtime = run_db(|| Ok(tokio::runtime::Handle::try_current().is_ok()))
            .expect("database worker returns");
        assert!(!observed_runtime);
    }
}
