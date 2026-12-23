use std::{fs, sync::Mutex, time::Duration};
use postgres::Client;
use reqwest::Client as HttpClient;

use crate::modules::api::{
    migrations,
    service::{ApiError, Settings},
    service::routes_state_database::{self, DatabaseConnection},
};

/// Locks the database connection for synchronous setup and test code.
#[path = "lock.rs"]
mod lock;
/// Sets the GitHub App webhook secret on application state.
#[path = "webhook.rs"]
mod webhook;
/// Tests the shared HTTP client timeout against a server that never answers.
#[cfg(test)]
#[path = "client_tests.rs"]
mod client_tests;

/// Longest time the shared HTTP client waits for one outgoing call (GitHub App calls included).
const SHARED_HTTP_TIMEOUT: Duration = Duration::from_secs(30);

/// Builds the shared HTTP client with a total timeout, so a hung call fails and is logged.
fn shared_http_client(timeout: Duration) -> Result<HttpClient, ApiError> {
    HttpClient::builder()
        .timeout(timeout)
        .build()
        .map_err(|error| ApiError::Configuration(format!("HTTP client: {error}")))
}

/// App state data used by the product API server.
pub struct AppState {
    /// Db value for this API data type.
    pub(crate) db: Mutex<DatabaseConnection>,
    /// Settings value for this API data type.
    pub(crate) settings: Settings,
    /// Client value for this API data type.
    pub(crate) client: HttpClient,
    /// Webhook secret of the GitHub App, or `None` when the webhook is off.
    pub(crate) webhook_secret: Option<String>,
}

impl AppState {
    /// Creates application state and initializes durable storage.
    ///
    /// # Errors
    ///
    /// Returns an error if required directories cannot be created, the database
    /// cannot be connected, or schema initialization fails.
    pub fn new(settings: Settings) -> Result<Self, ApiError> {
        fs::create_dir_all(&settings.artifacts_dir)?;
        let database_url = settings.database_url.clone();
        // `postgres::Client` is synchronous and internally drives a Tokio runtime. Create it
        // off the Axum runtime thread so startup remains safe when `AppState::new` is called
        // from the async server bootstrap.
        let db = std::thread::spawn(move || {
            let mut db = routes_state_database::connect(&database_url)?;
            migrations::run(&mut db)?;
            Ok::<Client, ApiError>(db)
        })
        .join()
        .map_err(|_worker_panic| {
            ApiError::Configuration("database initialization worker panicked".to_string())
        })??;
        Ok(Self {
            db: Mutex::new(DatabaseConnection::new(db)),
            settings,
            client: shared_http_client(SHARED_HTTP_TIMEOUT)?,
            webhook_secret: None,
        })
    }

    /// Runs one synchronous `PostgreSQL` operation away from Tokio runtime threads.
    ///
    /// The `postgres` crate owns an internal Tokio runtime and calls `block_on` for every
    /// query. Calling it from an Axum handler therefore panics with a nested-runtime error.
    /// Keeping the mutable connection behind this boundary also prevents a database-operation
    /// panic from poisoning the shared connection lock.
    ///
    /// # Errors
    ///
    /// Returns the operation error, a lock-poisoning error, or a configuration error when the
    /// dedicated database worker panics.
    pub(crate) fn with_db<T>(
        &self,
        operation: impl FnOnce(&mut Client) -> Result<T, ApiError> + Send,
    ) -> Result<T, ApiError>
    where
        T: Send,
    {
        std::thread::scope(|scope| {
            scope
                .spawn(|| {
                    let mut db = self.lock_live_db()?;
                    operation(&mut db)
                })
                .join()
                .map_err(|_panic| {
                    ApiError::Configuration("database operation worker panicked".to_string())
                })?
        })
    }
}
