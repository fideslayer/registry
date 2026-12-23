use std::ops::{Deref, DerefMut};
use std::time::{Duration, Instant};

use postgres::Client;

use crate::modules::api::service::ApiError;

/// Opens new `PostgreSQL` connections.
#[path = "database_connect.rs"]
mod database_connect;
pub(crate) use database_connect::connect;

/// Idle time after which a connection is pinged before its next use.
// shortcut: managed PostgreSQL closes connections idle for minutes; lower this if one closes sooner.
const PING_AFTER_IDLE: Duration = Duration::from_secs(30);

/// A synchronous `PostgreSQL` client whose teardown is kept off Tokio runtime threads.
///
/// The second field is the last use of a shared connection, or `None` for a connection
/// inside a transaction, which must never be replaced.
pub(crate) struct DatabaseConnection(Option<Client>, Option<Instant>);

impl DatabaseConnection {
    /// Creates a shared connection that reconnects after the server closes it.
    pub(crate) fn new(client: Client) -> Self {
        Self(Some(client), Some(Instant::now()))
    }

    /// Creates a connection inside a transaction: a reconnect would silently lose it.
    pub(crate) const fn pinned(client: Client) -> Self {
        Self(Some(client), None)
    }

    /// Replaces a shared client that the server closed.
    ///
    /// Managed `PostgreSQL` closes idle connections, and the sync client only learns of it
    /// when a query fails, so a client idle for [`PING_AFTER_IDLE`] is pinged first.
    ///
    /// # Errors
    ///
    /// Returns an error when the new connection fails.
    pub(crate) fn reconnect_if_closed(&mut self, database_url: &str) -> Result<(), ApiError> {
        let Some(last_use) = self.1 else { return Ok(()) };
        let idle = last_use.elapsed() >= PING_AFTER_IDLE;
        if self.is_closed() || (idle && self.is_valid(Duration::from_secs(5)).is_err()) {
            eprintln!("database connection closed after {:?}; reconnecting", last_use.elapsed());
            let client = connect(database_url).map_err(|error| ApiError::DbConnect(error.to_string()))?;
            *self = Self::new(client);
        }
        self.1 = Some(Instant::now());
        Ok(())
    }

    /// Makes a shared connection look idle, so its next use pings it.
    #[cfg(test)]
    pub(crate) fn mark_idle(&mut self) {
        self.1 = self.1.and_then(|_| Instant::now().checked_sub(PING_AFTER_IDLE));
    }
}

impl Deref for DatabaseConnection {
    type Target = Client;

    fn deref(&self) -> &Self::Target {
        self.0.as_ref().expect("database connection is present")
    }
}

impl DerefMut for DatabaseConnection {
    fn deref_mut(&mut self) -> &mut Self::Target {
        self.0.as_mut().expect("database connection is present")
    }
}

impl Drop for DatabaseConnection {
    fn drop(&mut self) {
        if let Some(client) = self.0.take() {
            std::mem::drop(std::thread::spawn(move || drop(client)).join());
        }
    }
}
