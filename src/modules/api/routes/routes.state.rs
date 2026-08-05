use std::{
    fs,
    sync::{Mutex, MutexGuard},
};

use reqwest::Client;
use rusqlite::Connection;

use crate::modules::api::{
    migrations,
    service::{ApiError, Settings},
};

/// App state data used by the product API server.
pub struct AppState {
    /// Db value for this API data type.
    pub(crate) db: Mutex<Connection>,
    /// Settings value for this API data type.
    pub(crate) settings: Settings,
    /// Client value for this API data type.
    pub(crate) client: Client,
}

impl AppState {
    /// Creates application state and initializes local storage.
    ///
    /// # Errors
    ///
    /// Returns an error if required directories cannot be created, the
    /// database cannot be opened, or schema initialization fails.
    pub fn new(settings: Settings) -> Result<Self, ApiError> {
        if let Some(parent) = settings.database_path.parent() {
            fs::create_dir_all(parent)?;
        }
        fs::create_dir_all(&settings.artifacts_dir)?;
        let mut db = Connection::open(&settings.database_path)?;
        migrations::run(&mut db)?;
        Ok(Self {
            db: Mutex::new(db),
            settings,
            client: Client::new(),
        })
    }

    /// Locks the database connection, logging the poison error instead of
    /// discarding it if a previous panic while holding the lock poisoned it.
    ///
    /// # Errors
    ///
    /// Returns `ApiError::StatePoisoned` if the lock is poisoned.
    pub(crate) fn lock_db(&self) -> Result<MutexGuard<'_, Connection>, ApiError> {
        self.db.lock().map_err(|poisoned| {
            eprintln!("state db mutex poisoned: {poisoned}");
            ApiError::StatePoisoned
        })
    }
}
