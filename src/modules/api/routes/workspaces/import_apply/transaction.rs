use std::sync::Mutex;
use crate::modules::api::service::{ApiError, AppState, routes_state_database::{self, DatabaseConnection}};

/// Runs the complete import on an isolated serializable connection, rolling back on error.
/// A separate state keeps other requests from borrowing the transaction connection.
pub(crate) fn import_transaction<T>(
    state: &AppState,
    operation: impl FnOnce(&AppState) -> Result<T, ApiError> + Send,
) -> Result<T, ApiError> where T: Send {
    std::thread::scope(|scope| {
        scope.spawn(|| {
            let mut db = routes_state_database::connect(&state.settings.database_url)?;
            db.batch_execute("BEGIN ISOLATION LEVEL SERIALIZABLE")?;
            let transaction = AppState {
                db: Mutex::new(DatabaseConnection::pinned(db)),
                settings: state.settings.clone(), client: state.client.clone(), webhook_secret: state.webhook_secret.clone(),
            };
            let result = operation(&transaction)?;
            transaction.with_db(|db| { db.batch_execute("COMMIT")?; Ok(()) })?;
            Ok(result)
        }).join().map_err(|_panic| ApiError::Configuration("import transaction worker panicked".to_string()))?
    })
}
